#[cfg(feature = "mpv")]
mod mpv_backend;
#[cfg(not(feature = "mpv"))]
mod stub_backend;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, RwLock};
use tracing::{error, info, warn};

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{
    PlaybackProgressEvent, PlaybackStateSnapshot, PlaybackStatus, QueueItem, Track,
    TrackChangedEvent, TrackSource,
};
use crate::providers::MediaHub;

#[derive(Debug)]
pub enum AudioCommand {
    PlayQueue {
        tracks: Vec<Track>,
        start_index: usize,
    },
    EnqueueNext(Track),
    EnqueueAppend(Track),
    EnqueueTracks {
        tracks: Vec<Track>,
        play_next: bool,
        insert_at: Option<usize>,
    },
    RemoveQueueItem(usize),
    ReorderQueueItem {
        from: usize,
        to: usize,
    },
    ClearUpcoming,
    Play,
    Pause,
    TogglePause,
    Stop,
    Next,
    Prev,
    SeekSecs(f64),
    SetVolume(f64),
    JumpTo(usize),
}

#[derive(Debug, Clone)]
pub enum MprisNotification {
    StateChanged(PlaybackStateSnapshot),
    Seeked(u64),
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: mpsc::UnboundedSender<AudioCommand>,
    state: Arc<RwLock<PlaybackStateSnapshot>>,
    db: Database,
    hub: MediaHub,
}

impl AudioEngine {
    pub fn spawn(
        app: AppHandle,
        db: Database,
        hub: MediaHub,
        mpris_tx: tokio::sync::broadcast::Sender<MprisNotification>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let initial_vol = db
            .get_setting("volume")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(85.0)
            .clamp(0.0, 100.0);

        let initial_state = PlaybackStateSnapshot {
            volume: initial_vol,
            ..PlaybackStateSnapshot::default()
        };
        let state = Arc::new(RwLock::new(initial_state));

        let engine = Self {
            tx,
            state: Arc::clone(&state),
            db: db.clone(),
            hub: hub.clone(),
        };

        let ctx = EngineContext {
            app,
            db,
            hub,
            state,
            mpris_tx,
            last_progress_emit: Instant::now() - Duration::from_secs(1),
            last_timeline_emit: Instant::now() - Duration::from_secs(15),
        };

        std::thread::Builder::new()
            .name("limusc-audio-engine".into())
            .spawn(move || {
                #[cfg(feature = "mpv")]
                mpv_backend::run_loop(rx, ctx);
                #[cfg(not(feature = "mpv"))]
                stub_backend::run_loop(rx, ctx);
            })
            .expect("failed to spawn audio engine thread");

        engine
    }

    pub async fn snapshot(&self) -> PlaybackStateSnapshot {
        self.state.read().await.clone()
    }

    pub fn send(&self, cmd: AudioCommand) -> AppResult<()> {
        self.tx
            .send(cmd)
            .map_err(|_| AppError::Audio("El hilo del motor de audio no está activo".into()))
    }

    pub async fn resolve_track_uri(&self, track: &Track) -> AppResult<(String, TrackSource)> {
        resolve_track_uri(&self.db, &self.hub, track).await
    }
}

pub(crate) async fn resolve_track_uri(
    db: &Database,
    hub: &MediaHub,
    track: &Track,
) -> AppResult<(String, TrackSource)> {
    // 1. Always prefer verified local file registered in SQLite.
    if let Ok(Some(record)) = db.get_downloaded_track(&track.rating_key) {
        if Path::new(&record.local_path).exists() {
            let uri = format!("file://{}", record.local_path);
            return Ok((uri, TrackSource::Local));
        } else {
            warn!(
                "Local file missing for {}, falling back: {}",
                track.rating_key, record.local_path
            );
        }
    }

    // 2. Respect global Offline Only switch.
    if hub.is_offline_only().await {
        return Err(AppError::OfflineTrackUnavailable(format!(
            "\"{}\"",
            track.title
        )));
    }

    // 3. Direct Play URL straight from Plex or Jellyfin (no transcode).
    if track.part_key.is_empty() && track.provider == crate::models::MediaProvider::Plex {
        return Err(AppError::Audio(format!(
            "La pista \"{}\" no contiene Part.key para Direct Play",
            track.title
        )));
    }
    let url = hub.build_direct_play_url(track).await?;
    Ok((url, TrackSource::PlexDirectPlay))
}

pub(crate) fn resolve_track_source_sync(db: &Database, track: &Track) -> TrackSource {
    if let Ok(Some(record)) = db.get_downloaded_track(&track.rating_key) {
        if Path::new(&record.local_path).exists() {
            return TrackSource::Local;
        }
    }
    TrackSource::PlexDirectPlay
}

#[cfg_attr(not(feature = "mpv"), allow(dead_code))]
pub(crate) struct EngineContext {
    pub app: AppHandle,
    pub db: Database,
    pub hub: MediaHub,
    pub state: Arc<RwLock<PlaybackStateSnapshot>>,
    pub mpris_tx: tokio::sync::broadcast::Sender<MprisNotification>,
    pub last_progress_emit: Instant,
    pub last_timeline_emit: Instant,
}

#[cfg_attr(not(feature = "mpv"), allow(dead_code))]
impl EngineContext {
    pub fn resolve_uri_blocking(&self, track: &Track) -> AppResult<(String, TrackSource)> {
        tauri::async_runtime::block_on(resolve_track_uri(&self.db, &self.hub, track))
    }

    pub fn update_state_sync<F>(&self, f: F) -> PlaybackStateSnapshot
    where
        F: FnOnce(&mut PlaybackStateSnapshot),
    {
        let mut guard = self.state.blocking_write();
        f(&mut guard);
        guard.clone()
    }

    pub fn emit_state(&self, snapshot: &PlaybackStateSnapshot) {
        let _ = self.app.emit("playback:state", snapshot);
        let _ = self.mpris_tx.send(MprisNotification::StateChanged(snapshot.clone()));
    }

    pub fn emit_progress(&mut self, snapshot: &PlaybackStateSnapshot, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(self.last_progress_emit) < Duration::from_millis(250) {
            return;
        }
        self.last_progress_emit = now;
        let payload = PlaybackProgressEvent {
            position_ms: snapshot.position_ms,
            duration_ms: snapshot.duration_ms,
            cache_duration_secs: snapshot.cache_duration_secs,
            status: snapshot.status,
        };
        let _ = self.app.emit("playback:progress", payload);

        if force || now.duration_since(self.last_timeline_emit) >= Duration::from_secs(10) {
            self.report_timeline(snapshot);
        }
    }

    pub fn emit_track_changed(&self, snapshot: &PlaybackStateSnapshot) {
        let next_track = snapshot
            .current_index
            .and_then(|idx| snapshot.queue.get(idx + 1))
            .map(|item| item.track.clone());

        let payload = TrackChangedEvent {
            index: snapshot.current_index,
            track: snapshot.current_track.clone(),
            source: snapshot.current_source,
            next_track,
            queue: snapshot.queue.clone(),
        };
        let _ = self.app.emit("playback:track-changed", payload);
        let _ = self.mpris_tx.send(MprisNotification::StateChanged(snapshot.clone()));
    }

    pub fn emit_error(&self, message: impl Into<String>) {
        let msg = message.into();
        error!("AudioEngine error: {msg}");
        let _ = self.app.emit("playback:error", serde_json::json!({ "message": msg }));
    }

    pub fn emit_seeked(&self, position_ms: u64) {
        let _ = self.mpris_tx.send(MprisNotification::Seeked(position_ms));
    }

    pub fn report_timeline(&mut self, snapshot: &PlaybackStateSnapshot) {
        self.last_timeline_emit = Instant::now();
        let Some(ref track) = snapshot.current_track else {
            return;
        };
        let state_str = match snapshot.status {
            PlaybackStatus::Playing => "playing",
            PlaybackStatus::Paused => "paused",
            PlaybackStatus::Buffering => "buffering",
            PlaybackStatus::Stopped => "stopped",
        };
        let hub = self.hub.clone();
        let track_clone = track.clone();
        let pos_ms = snapshot.position_ms;
        let dur_ms = snapshot.duration_ms.max(track.duration_ms);
        tauri::async_runtime::spawn(async move {
            hub.report_playback(&track_clone, state_str, pos_ms, dur_ms)
                .await;
        });
    }

    pub fn build_queue_items(&self, tracks: Vec<Track>) -> Vec<QueueItem> {
        tracks
            .into_iter()
            .map(|track| {
                let source = resolve_track_source_sync(&self.db, &track);
                QueueItem {
                    track,
                    source,
                    prefetched: false,
                }
            })
            .collect()
    }

    pub fn save_volume(&self, volume: f64) {
        let _ = self.db.set_setting("volume", &format!("{volume:.1}"));
        info!("Volume persisted: {volume:.1}%");
    }
}

/// Pure helper to remove an upcoming queue entry (never removes the active track).
/// Returns `(removed, new_current_index)`.
pub(crate) fn apply_queue_remove(
    queue: &mut Vec<QueueItem>,
    current_index: Option<usize>,
    remove_idx: usize,
) -> (bool, Option<usize>) {
    if remove_idx >= queue.len() || Some(remove_idx) == current_index {
        return (false, current_index);
    }
    queue.remove(remove_idx);
    let next_current = current_index.map(|ci| if remove_idx < ci { ci - 1 } else { ci });
    (true, next_current)
}

/// Pure helper to reorder a pending queue entry into `to` (insertion index before removal).
/// Never moves or displaces past the currently playing track index.
/// Returns `true` if the order actually changed.
pub(crate) fn apply_queue_reorder(
    queue: &mut Vec<QueueItem>,
    current_index: Option<usize>,
    from: usize,
    to: usize,
) -> bool {
    let len = queue.len();
    if from >= len || len < 2 {
        return false;
    }
    if Some(from) == current_index {
        return false;
    }
    let min_allowed = current_index.map(|ci| if from > ci { ci + 1 } else { 0 }).unwrap_or(0);
    let clamped_to = to.clamp(min_allowed, len);
    let target = if from < clamped_to {
        clamped_to.saturating_sub(1)
    } else {
        clamped_to
    }
    .clamp(min_allowed, len - 1);

    if from == target {
        return false;
    }

    let item = queue.remove(from);
    queue.insert(target, item);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AudioSpecs;

    fn make_item(id: &str) -> QueueItem {
        QueueItem {
            track: Track {
                provider: crate::models::MediaProvider::Plex,
                rating_key: id.to_string(),
                key: format!("/library/metadata/{id}"),
                album_rating_key: None,
                artist_rating_key: None,
                title: format!("Track {id}"),
                artist_name: "Artist".into(),
                album_title: "Album".into(),
                track_index: None,
                disc_index: None,
                duration_ms: 1000,
                thumb_key: None,
                part_key: String::new(),
                file_size_bytes: None,
                specs: AudioSpecs::default(),
                is_local: false,
                local_path: None,
                cover_path: None,
            },
            source: TrackSource::PlexDirectPlay,
            prefetched: false,
        }
    }

    fn keys(queue: &[QueueItem]) -> Vec<&str> {
        queue.iter().map(|q| q.track.rating_key.as_str()).collect()
    }

    #[test]
    fn test_queue_remove_respects_current() {
        let mut q = vec![make_item("1"), make_item("2"), make_item("3")];
        assert_eq!(apply_queue_remove(&mut q, Some(1), 1), (false, Some(1)));
        assert_eq!(keys(&q), vec!["1", "2", "3"]);

        assert_eq!(apply_queue_remove(&mut q, Some(1), 2), (true, Some(1)));
        assert_eq!(keys(&q), vec!["1", "2"]);

        assert_eq!(apply_queue_remove(&mut q, Some(1), 0), (true, Some(0)));
        assert_eq!(keys(&q), vec!["2"]);
    }

    #[test]
    fn test_queue_reorder_moves_upcoming_only() {
        let mut q = vec![make_item("0"), make_item("1"), make_item("2"), make_item("3")];
        // Cannot move active track 0
        assert!(!apply_queue_reorder(&mut q, Some(0), 0, 2));
        // Move 3 -> before 1
        assert!(apply_queue_reorder(&mut q, Some(0), 3, 1));
        assert_eq!(keys(&q), vec!["0", "3", "1", "2"]);
        // Move 3 -> end (index 4)
        assert!(apply_queue_reorder(&mut q, Some(0), 1, 4));
        assert_eq!(keys(&q), vec!["0", "1", "2", "3"]);
        // Cannot move upcoming track 2 before active track 0
        assert!(apply_queue_reorder(&mut q, Some(0), 2, 0));
        assert_eq!(keys(&q), vec!["0", "2", "1", "3"]);
    }
}

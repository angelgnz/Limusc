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
use crate::plex_api::PlexClient;

#[derive(Debug)]
pub enum AudioCommand {
    PlayQueue {
        tracks: Vec<Track>,
        start_index: usize,
    },
    EnqueueNext(Track),
    EnqueueAppend(Track),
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
    plex: PlexClient,
}

impl AudioEngine {
    pub fn spawn(
        app: AppHandle,
        db: Database,
        plex: PlexClient,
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
            plex: plex.clone(),
        };

        let ctx = EngineContext {
            app,
            db,
            plex,
            state,
            mpris_tx,
            last_progress_emit: Instant::now() - Duration::from_secs(1),
            last_timeline_emit: Instant::now() - Duration::from_secs(15),
        };

        std::thread::Builder::new()
            .name("tono-audio-engine".into())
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
        resolve_track_uri(&self.db, &self.plex, track).await
    }
}

pub(crate) async fn resolve_track_uri(
    db: &Database,
    plex: &PlexClient,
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
    if plex.is_offline_only().await {
        return Err(AppError::OfflineTrackUnavailable(format!(
            "\"{}\"",
            track.title
        )));
    }

    // 3. Direct Play URL straight from Plex Media Server (no transcode).
    if track.part_key.is_empty() {
        return Err(AppError::Audio(format!(
            "La pista \"{}\" no contiene Part.key para Direct Play",
            track.title
        )));
    }
    let url = plex.build_direct_play_url(&track.part_key).await?;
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
    pub plex: PlexClient,
    pub state: Arc<RwLock<PlaybackStateSnapshot>>,
    pub mpris_tx: tokio::sync::broadcast::Sender<MprisNotification>,
    pub last_progress_emit: Instant,
    pub last_timeline_emit: Instant,
}

#[cfg_attr(not(feature = "mpv"), allow(dead_code))]
impl EngineContext {
    pub fn resolve_uri_blocking(&self, track: &Track) -> AppResult<(String, TrackSource)> {
        tauri::async_runtime::block_on(resolve_track_uri(&self.db, &self.plex, track))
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
        let plex = self.plex.clone();
        let rating_key = track.rating_key.clone();
        let key = track.key.clone();
        let pos_ms = snapshot.position_ms;
        let dur_ms = snapshot.duration_ms.max(track.duration_ms);
        tauri::async_runtime::spawn(async move {
            plex.report_timeline(&rating_key, &key, state_str, pos_ms, dur_ms)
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

use std::sync::Arc;

use mpris_server::zbus::{fdo, Result as ZbusResult};
use mpris_server::{
    LoopStatus, Metadata, PlaybackRate, PlaybackStatus as MprisStatus, PlayerInterface, Property,
    RootInterface, Server, Signal, Time, TrackId, Volume,
};
use tokio::sync::{broadcast, RwLock};
use tracing::{info, warn};

use crate::audio_engine::{AudioCommand, AudioEngine, MprisNotification};
use crate::models::{PlaybackStateSnapshot, PlaybackStatus};

struct LimuscMpris {
    app: tauri::AppHandle,
    engine: AudioEngine,
    snapshot: Arc<RwLock<PlaybackStateSnapshot>>,
}

impl RootInterface for LimuscMpris {
    async fn raise(&self) -> fdo::Result<()> {
        crate::show_main_window(&self.app);
        Ok(())
    }

    async fn quit(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Stop);
        self.app.exit(0);
        Ok(())
    }

    async fn can_quit(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn set_fullscreen(&self, _fullscreen: bool) -> ZbusResult<()> {
        Ok(())
    }

    async fn can_set_fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn can_raise(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn has_track_list(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn identity(&self) -> fdo::Result<String> {
        Ok("Limusc".to_string())
    }

    async fn desktop_entry(&self) -> fdo::Result<String> {
        Ok("limusc".to_string())
    }

    async fn supported_uri_schemes(&self) -> fdo::Result<Vec<String>> {
        Ok(vec!["file".into(), "http".into(), "https".into()])
    }

    async fn supported_mime_types(&self) -> fdo::Result<Vec<String>> {
        Ok(vec![
            "audio/flac".into(),
            "audio/mpeg".into(),
            "audio/ogg".into(),
            "audio/mp4".into(),
            "audio/x-wav".into(),
        ])
    }
}

impl PlayerInterface for LimuscMpris {
    async fn next(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Next);
        Ok(())
    }

    async fn previous(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Prev);
        Ok(())
    }

    async fn pause(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Pause);
        Ok(())
    }

    async fn play_pause(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::TogglePause);
        Ok(())
    }

    async fn stop(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Stop);
        Ok(())
    }

    async fn play(&self) -> fdo::Result<()> {
        let _ = self.engine.send(AudioCommand::Play);
        Ok(())
    }

    async fn seek(&self, offset: Time) -> fdo::Result<()> {
        let current_ms = self.snapshot.read().await.position_ms as i64;
        let target_ms = (current_ms + offset.as_millis()).max(0) as f64;
        let _ = self.engine.send(AudioCommand::SeekSecs(target_ms / 1000.0));
        Ok(())
    }

    async fn set_position(&self, _track_id: TrackId, position: Time) -> fdo::Result<()> {
        let target_secs = position.as_millis().max(0) as f64 / 1000.0;
        let _ = self.engine.send(AudioCommand::SeekSecs(target_secs));
        Ok(())
    }

    async fn open_uri(&self, _uri: String) -> fdo::Result<()> {
        Ok(())
    }

    async fn playback_status(&self) -> fdo::Result<MprisStatus> {
        Ok(to_mpris_status(self.snapshot.read().await.status))
    }

    async fn loop_status(&self) -> fdo::Result<LoopStatus> {
        Ok(LoopStatus::None)
    }

    async fn set_loop_status(&self, _loop_status: LoopStatus) -> ZbusResult<()> {
        Ok(())
    }

    async fn rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    async fn set_rate(&self, _rate: PlaybackRate) -> ZbusResult<()> {
        Ok(())
    }

    async fn shuffle(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn set_shuffle(&self, _shuffle: bool) -> ZbusResult<()> {
        Ok(())
    }

    async fn metadata(&self) -> fdo::Result<Metadata> {
        let snap = self.snapshot.read().await;
        Ok(build_metadata(&snap))
    }

    async fn volume(&self) -> fdo::Result<Volume> {
        Ok((self.snapshot.read().await.volume / 100.0).clamp(0.0, 1.0))
    }

    async fn set_volume(&self, volume: Volume) -> ZbusResult<()> {
        let _ = self
            .engine
            .send(AudioCommand::SetVolume((volume * 100.0).clamp(0.0, 100.0)));
        Ok(())
    }

    async fn position(&self) -> fdo::Result<Time> {
        let pos_ms = self.engine.snapshot().await.position_ms as i64;
        Ok(Time::from_millis(pos_ms))
    }

    async fn minimum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    async fn maximum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    async fn can_go_next(&self) -> fdo::Result<bool> {
        let snap = self.snapshot.read().await;
        Ok(snap
            .current_index
            .map(|i| i + 1 < snap.queue.len())
            .unwrap_or(false))
    }

    async fn can_go_previous(&self) -> fdo::Result<bool> {
        let snap = self.snapshot.read().await;
        Ok(snap.current_track.is_some())
    }

    async fn can_play(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn can_pause(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn can_seek(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn can_control(&self) -> fdo::Result<bool> {
        Ok(true)
    }
}

fn to_mpris_status(status: PlaybackStatus) -> MprisStatus {
    match status {
        PlaybackStatus::Playing | PlaybackStatus::Buffering => MprisStatus::Playing,
        PlaybackStatus::Paused => MprisStatus::Paused,
        PlaybackStatus::Stopped => MprisStatus::Stopped,
    }
}

fn build_metadata(snap: &PlaybackStateSnapshot) -> Metadata {
    let Some(ref track) = snap.current_track else {
        return Metadata::builder().trackid(TrackId::NO_TRACK).build();
    };

    let safe_id: String = track
        .rating_key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    let track_path = format!("/dev/limusc/player/track/{}", if safe_id.is_empty() { "0" } else { &safe_id });
    let track_id = TrackId::try_from(track_path).unwrap_or(TrackId::NO_TRACK);

    let mut builder = Metadata::builder()
        .trackid(track_id)
        .title(&track.title)
        .artist(vec![track.artist_name.clone()])
        .album(&track.album_title)
        .length(Time::from_millis(snap.duration_ms.max(track.duration_ms) as i64));

    if let Some(ref cover) = track.cover_path {
        builder = builder.art_url(format!("file://{cover}"));
    }

    builder.build()
}

pub fn spawn_mpris_server(
    app: tauri::AppHandle,
    engine: AudioEngine,
    mut rx: broadcast::Receiver<MprisNotification>,
) {
    tauri::async_runtime::spawn(async move {
        let initial = engine.snapshot().await;
        let snapshot = Arc::new(RwLock::new(initial));
        let iface = LimuscMpris {
            app,
            engine,
            snapshot: Arc::clone(&snapshot),
        };

        let server = match Server::new("limusc", iface).await {
            Ok(s) => {
                info!("MPRIS2 D-Bus server registered at org.mpris.MediaPlayer2.limusc");
                s
            }
            Err(err) => {
                warn!("MPRIS2 unavailable on this session bus: {err}");
                return;
            }
        };

        while let Ok(note) = rx.recv().await {
            match note {
                MprisNotification::StateChanged(new_snap) => {
                    let prev_track = snapshot
                        .read()
                        .await
                        .current_track
                        .as_ref()
                        .map(|t| t.rating_key.clone());
                    let prev_status = snapshot.read().await.status;
                    let prev_vol = snapshot.read().await.volume;
                    let (prev_can_next, prev_can_prev) = {
                        let s = snapshot.read().await;
                        (
                            s.current_index.map(|i| i + 1 < s.queue.len()).unwrap_or(false),
                            s.current_track.is_some(),
                        )
                    };

                    *snapshot.write().await = new_snap.clone();

                    let mut props = Vec::new();
                    if new_snap.status != prev_status {
                        props.push(Property::PlaybackStatus(to_mpris_status(new_snap.status)));
                    }
                    let new_track = new_snap.current_track.as_ref().map(|t| t.rating_key.clone());
                    if new_track != prev_track {
                        props.push(Property::Metadata(build_metadata(&new_snap)));
                    }
                    let can_next = new_snap
                        .current_index
                        .map(|i| i + 1 < new_snap.queue.len())
                        .unwrap_or(false);
                    let can_prev = new_snap.current_track.is_some();
                    if can_next != prev_can_next {
                        props.push(Property::CanGoNext(can_next));
                    }
                    if can_prev != prev_can_prev {
                        props.push(Property::CanGoPrevious(can_prev));
                    }
                    if (new_snap.volume - prev_vol).abs() > 0.4 {
                        props.push(Property::Volume((new_snap.volume / 100.0).clamp(0.0, 1.0)));
                    }
                    if !props.is_empty() {
                        let _ = server.properties_changed(props).await;
                    }
                }
                MprisNotification::Seeked(pos_ms) => {
                    let _ = server
                        .emit(Signal::Seeked {
                            position: Time::from_millis(pos_ms as i64),
                        })
                        .await;
                }
            }
        }
    });
}

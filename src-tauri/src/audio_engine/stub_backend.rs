use tokio::sync::mpsc;
use tracing::warn;

use crate::audio_engine::{AudioCommand, EngineContext};
use crate::models::{PlaybackStatus, QueueItem};

/// Fallback audio backend used only when compiled with `--no-default-features`
/// on systems that do not have `libmpv` installed yet.
pub fn run_loop(mut rx: mpsc::UnboundedReceiver<AudioCommand>, ctx: EngineContext) {
    let mut queue: Vec<QueueItem> = Vec::new();

    while let Some(cmd) = rx.blocking_recv() {
        match cmd {
            AudioCommand::PlayQueue {
                tracks,
                start_index,
            } => {
                if tracks.is_empty() {
                    continue;
                }
                queue = ctx.build_queue_items(tracks);
                let idx = start_index.min(queue.len() - 1);
                let track = queue[idx].track.clone();
                let source = queue[idx].source;
                let snap = ctx.update_state_sync(|s| {
                    s.current_index = Some(idx);
                    s.current_track = Some(track.clone());
                    s.current_source = Some(source);
                    s.queue = queue.clone();
                    s.duration_ms = track.duration_ms;
                    s.position_ms = 0;
                    s.status = PlaybackStatus::Paused;
                });
                ctx.emit_track_changed(&snap);
                ctx.emit_state(&snap);
                ctx.emit_error(
                    "libmpv no está habilitado en este binario. Instala mpv (`sudo pacman -S mpv`) y compila sin --no-default-features.",
                );
            }
            AudioCommand::EnqueueNext(track) => {
                let source = crate::audio_engine::resolve_track_source_sync(&ctx.db, &track);
                queue.insert(
                    0.min(queue.len()),
                    QueueItem {
                        track,
                        source,
                        prefetched: false,
                    },
                );
                let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                ctx.emit_state(&snap);
            }
            AudioCommand::EnqueueAppend(track) => {
                let source = crate::audio_engine::resolve_track_source_sync(&ctx.db, &track);
                queue.push(QueueItem {
                    track,
                    source,
                    prefetched: false,
                });
                let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                ctx.emit_state(&snap);
            }
            AudioCommand::SetVolume(vol) => {
                let clamped = vol.clamp(0.0, 100.0);
                ctx.save_volume(clamped);
                let snap = ctx.update_state_sync(|s| s.volume = clamped);
                ctx.emit_state(&snap);
            }
            AudioCommand::Stop => {
                let snap = ctx.update_state_sync(|s| {
                    s.status = PlaybackStatus::Stopped;
                    s.position_ms = 0;
                });
                ctx.emit_state(&snap);
            }
            _ => {
                warn!("Audio command ignored: compiled without `mpv` feature");
            }
        }
    }
}

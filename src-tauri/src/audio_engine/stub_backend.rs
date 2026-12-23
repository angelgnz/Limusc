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
            AudioCommand::EnqueueTracks {
                tracks,
                play_next,
                insert_at,
            } => {
                if tracks.is_empty() {
                    continue;
                }
                let items = ctx.build_queue_items(tracks);
                let current_idx = ctx.state.blocking_read().current_index;
                let target = match insert_at {
                    Some(pos) => pos
                        .clamp(current_idx.map(|ci| ci + 1).unwrap_or(0), queue.len()),
                    None if play_next => current_idx.map(|ci| ci + 1).unwrap_or(0).min(queue.len()),
                    None => queue.len(),
                };
                for (offset, item) in items.into_iter().enumerate() {
                    queue.insert(target + offset, item);
                }
                let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                ctx.emit_state(&snap);
            }
            AudioCommand::RemoveQueueItem(remove_idx) => {
                let current_idx = ctx.state.blocking_read().current_index;
                let (removed, next_ci) =
                    crate::audio_engine::apply_queue_remove(&mut queue, current_idx, remove_idx);
                if removed {
                    let snap = ctx.update_state_sync(|s| {
                        s.current_index = next_ci;
                        s.queue = queue.clone();
                    });
                    ctx.emit_state(&snap);
                }
            }
            AudioCommand::ReorderQueueItem { from, to } => {
                let current_idx = ctx.state.blocking_read().current_index;
                if crate::audio_engine::apply_queue_reorder(&mut queue, current_idx, from, to) {
                    let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                    ctx.emit_state(&snap);
                }
            }
            AudioCommand::ClearUpcoming => {
                let current_idx = ctx.state.blocking_read().current_index;
                if let Some(ci) = current_idx {
                    queue.truncate(ci + 1);
                } else {
                    queue.clear();
                }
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

use libmpv2::events::{Event, PropertyData};
use libmpv2::{Format, Mpv};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

use crate::audio_engine::{AudioCommand, EngineContext};
use crate::models::{PlaybackStatus, QueueItem, Track};

const PROP_PAUSE: u64 = 1;
const PROP_TIME_POS: u64 = 2;
const PROP_DURATION: u64 = 3;
const PROP_PLAYLIST_POS: u64 = 4;
const PROP_VOLUME: u64 = 5;
const PROP_CACHE_DUR: u64 = 6;
const PROP_IDLE: u64 = 7;

fn create_mpv(initial_volume: f64) -> Result<Mpv, libmpv2::Error> {
    // GTK/WebKitGTK initializes LC_ALL from the user's locale (e.g. es_*);
    // libmpv strictly requires LC_NUMERIC="C" before mpv_create().
    #[cfg(unix)]
    unsafe {
        libc::setlocale(libc::LC_NUMERIC, c"C".as_ptr());
    }

    let mpv = Mpv::with_initializer(|init| {
        // Pure audio pipeline over PipeWire (no video, no disk cache)
        init.set_option("vid", "no")?;
        init.set_option("audio-display", "no")?;
        init.set_option("ao", "pipewire,pulse,alsa")?;
        init.set_option("idle", "yes")?;
        init.set_option("keep-open", "no")?;

        // Real gapless playback with in-memory prefetching (never writes audio cache to disk)
        init.set_option("gapless-audio", "yes")?;
        init.set_option("prefetch-playlist", "yes")?;
        init.set_option("cache", "yes")?;
        init.set_option("cache-on-disk", "no")?;
        init.set_option("demuxer-max-bytes", "32MiB")?;
        init.set_option("demuxer-max-back-bytes", "8MiB")?;
        init.set_option("volume", initial_volume)?;
        init.set_option("volume-max", 100i64)?;
        Ok(())
    })?;

    mpv.observe_property("pause", Format::Flag, PROP_PAUSE)?;
    mpv.observe_property("time-pos", Format::Double, PROP_TIME_POS)?;
    mpv.observe_property("duration", Format::Double, PROP_DURATION)?;
    mpv.observe_property("playlist-pos", Format::Int64, PROP_PLAYLIST_POS)?;
    mpv.observe_property("volume", Format::Double, PROP_VOLUME)?;
    mpv.observe_property("demuxer-cache-duration", Format::Double, PROP_CACHE_DUR)?;
    mpv.observe_property("idle-active", Format::Flag, PROP_IDLE)?;

    Ok(mpv)
}

/// Ensures at least the next 2 tracks after `current_idx` are appended into libmpv's
/// internal playlist so `prefetch-playlist=yes` preloads them in RAM before EOF.
fn sync_gapless_window(
    mpv: &Mpv,
    ctx: &EngineContext,
    queue: &mut [QueueItem],
    mpv_playlist_len: &mut usize,
    current_idx: usize,
) {
    let target_end = (current_idx + 3).min(queue.len());
    while *mpv_playlist_len < target_end {
        let next_idx = *mpv_playlist_len;
        let track = queue[next_idx].track.clone();
        match ctx.resolve_uri_blocking(&track) {
            Ok((uri, source)) => {
                if let Err(err) = mpv.command("loadfile", &[&uri, "append"]) {
                    warn!("Failed to append track {} for gapless prefetch: {err}", track.title);
                    break;
                }
                queue[next_idx].source = source;
                queue[next_idx].prefetched = true;
                *mpv_playlist_len += 1;
                debug!("Prefetched queue[{next_idx}] ({:?}): {}", source, track.title);
            }
            Err(err) => {
                warn!("Cannot resolve upcoming track {}: {err}", track.title);
                break;
            }
        }
    }
}

/// Removes all libmpv playlist entries strictly after the active track
/// and re-populates the in-memory gapless prefetch window without interrupting playback.
fn resync_mpv_future(
    mpv: &Mpv,
    ctx: &EngineContext,
    queue: &mut [QueueItem],
    current_idx: usize,
    mpv_origin_idx: usize,
    mpv_playlist_len: &mut usize,
) {
    let keep_mpv = current_idx.saturating_sub(mpv_origin_idx) + 1;
    while *mpv_playlist_len > keep_mpv {
        let _ = mpv.command("playlist-remove", &[&keep_mpv.to_string()]);
        *mpv_playlist_len -= 1;
    }
    for item in queue.iter_mut().skip(current_idx + 1) {
        item.prefetched = false;
    }
    let mut abs_len = mpv_origin_idx + *mpv_playlist_len;
    sync_gapless_window(mpv, ctx, queue, &mut abs_len, current_idx);
    *mpv_playlist_len = abs_len.saturating_sub(mpv_origin_idx);
}

fn load_and_play_from(
    mpv: &Mpv,
    ctx: &mut EngineContext,
    queue: &mut Vec<QueueItem>,
    start_idx: usize,
    mpv_playlist_len: &mut usize,
) {
    let Some(item) = queue.get_mut(start_idx) else {
        return;
    };
    let track = item.track.clone();
    let (uri, source) = match ctx.resolve_uri_blocking(&track) {
        Ok(res) => res,
        Err(err) => {
            ctx.emit_error(err.to_string());
            return;
        }
    };

    item.source = source;
    item.prefetched = true;

    if let Err(err) = mpv.command("loadfile", &[&uri, "replace"]) {
        ctx.emit_error(format!("Error reproduciendo \"{}\": {err}", track.title));
        return;
    }
    let _ = mpv.set_property("pause", false);

    // Rebuild the queue slice starting from start_idx so libmpv's playlist-pos 0 matches index 0.
    // Wait — preserve earlier items for `prev_track` by storing full queue and tracking offset.
    *mpv_playlist_len = 1;
    // Mark earlier items unprefetched; mpv starts at start_idx.
    for (i, q) in queue.iter_mut().enumerate() {
        q.prefetched = i == start_idx;
    }

    // Append upcoming tracks right after current in mpv (pos 1, 2...)
    let mut appended = 0usize;
    let target_end = (start_idx + 3).min(queue.len());
    for next_idx in (start_idx + 1)..target_end {
        let next_track = queue[next_idx].track.clone();
        match ctx.resolve_uri_blocking(&next_track) {
            Ok((next_uri, next_source)) => {
                if mpv.command("loadfile", &[&next_uri, "append"]).is_ok() {
                    queue[next_idx].source = next_source;
                    queue[next_idx].prefetched = true;
                    appended += 1;
                }
            }
            Err(err) => {
                warn!("Prefetch skipped for {}: {err}", next_track.title);
                break;
            }
        }
    }
    *mpv_playlist_len = 1 + appended;

    let snap = ctx.update_state_sync(|s| {
        s.status = PlaybackStatus::Playing;
        s.current_index = Some(start_idx);
        s.current_track = Some(track.clone());
        s.current_source = Some(source);
        s.queue = queue.clone();
        s.position_ms = 0;
        s.duration_ms = track.duration_ms;
        s.gapless_active = true;
    });
    ctx.emit_track_changed(&snap);
    ctx.emit_state(&snap);
    ctx.report_timeline(&snap);
}

pub fn run_loop(mut rx: mpsc::UnboundedReceiver<AudioCommand>, mut ctx: EngineContext) {
    let initial_vol = ctx.state.blocking_read().volume;
    let mpv = match create_mpv(initial_vol) {
        Ok(m) => {
            info!("libmpv initialized (gapless-audio=yes, prefetch-playlist=yes, ao=pipewire)");
            m
        }
        Err(err) => {
            ctx.emit_error(format!("No se pudo inicializar libmpv: {err}"));
            return;
        }
    };

    let mut queue: Vec<QueueItem> = Vec::new();
    let mut mpv_origin_idx: usize = 0;
    let mut mpv_playlist_len: usize = 0;
    let mut last_mpv_pos: i64 = -1;

    loop {
        // 1. Drain pending commands from UI / MPRIS
        loop {
            match rx.try_recv() {
                Ok(cmd) => match cmd {
                    AudioCommand::PlayQueue {
                        tracks,
                        start_index,
                    } => {
                        if tracks.is_empty() {
                            continue;
                        }
                        queue = ctx.build_queue_items(tracks);
                        let idx = start_index.min(queue.len() - 1);
                        mpv_origin_idx = idx;
                        last_mpv_pos = 0;
                        load_and_play_from(&mpv, &mut ctx, &mut queue, idx, &mut mpv_playlist_len);
                    }
                    AudioCommand::EnqueueNext(track) => {
                        let source = crate::audio_engine::resolve_track_source_sync(&ctx.db, &track);
                        let item = QueueItem {
                            track,
                            source,
                            prefetched: false,
                        };
                        let current_idx = ctx.state.blocking_read().current_index;
                        if let Some(ci) = current_idx {
                            let insert_at = (ci + 1).min(queue.len());
                            queue.insert(insert_at, item);
                            // Refresh entries after current in mpv
                            let keep_mpv = (ci - mpv_origin_idx) + 1;
                            for _ in keep_mpv..mpv_playlist_len {
                                let _ = mpv.command("playlist-remove", &[&keep_mpv.to_string()]);
                            }
                            mpv_playlist_len = keep_mpv;
                            let mut abs_len = mpv_origin_idx + mpv_playlist_len;
                            sync_gapless_window(&mpv, &ctx, &mut queue, &mut abs_len, ci);
                            mpv_playlist_len = abs_len.saturating_sub(mpv_origin_idx);
                        } else {
                            queue.push(item);
                            mpv_origin_idx = 0;
                            last_mpv_pos = 0;
                            load_and_play_from(&mpv, &mut ctx, &mut queue, 0, &mut mpv_playlist_len);
                        }
                        let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                        ctx.emit_state(&snap);
                    }
                    AudioCommand::EnqueueAppend(track) => {
                        let source = crate::audio_engine::resolve_track_source_sync(&ctx.db, &track);
                        let item = QueueItem {
                            track,
                            source,
                            prefetched: false,
                        };
                        queue.push(item);
                        let current_idx = ctx.state.blocking_read().current_index;
                        if let Some(ci) = current_idx {
                            let mut abs_len = mpv_origin_idx + mpv_playlist_len;
                            sync_gapless_window(&mpv, &ctx, &mut queue, &mut abs_len, ci);
                            mpv_playlist_len = abs_len.saturating_sub(mpv_origin_idx);
                        } else {
                            mpv_origin_idx = 0;
                            last_mpv_pos = 0;
                            load_and_play_from(&mpv, &mut ctx, &mut queue, 0, &mut mpv_playlist_len);
                        }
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
                        let new_items = ctx.build_queue_items(tracks);
                        let current_idx = ctx.state.blocking_read().current_index;
                        if let Some(ci) = current_idx {
                            let target = match insert_at {
                                Some(pos) => pos.clamp(ci + 1, queue.len()),
                                None if play_next => (ci + 1).min(queue.len()),
                                None => queue.len(),
                            };
                            for (offset, item) in new_items.into_iter().enumerate() {
                                queue.insert(target + offset, item);
                            }
                            resync_mpv_future(
                                &mpv,
                                &ctx,
                                &mut queue,
                                ci,
                                mpv_origin_idx,
                                &mut mpv_playlist_len,
                            );
                            let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                            ctx.emit_state(&snap);
                        } else {
                            let target = insert_at.unwrap_or(queue.len()).min(queue.len());
                            for (offset, item) in new_items.into_iter().enumerate() {
                                queue.insert(target + offset, item);
                            }
                            mpv_origin_idx = 0;
                            last_mpv_pos = 0;
                            load_and_play_from(&mpv, &mut ctx, &mut queue, 0, &mut mpv_playlist_len);
                        }
                    }
                    AudioCommand::RemoveQueueItem(remove_idx) => {
                        let current_idx = ctx.state.blocking_read().current_index;
                        let (removed, next_ci) =
                            crate::audio_engine::apply_queue_remove(&mut queue, current_idx, remove_idx);
                        if !removed {
                            continue;
                        }
                        if let Some(ci) = next_ci {
                            if remove_idx < current_idx.unwrap_or(0) {
                                mpv_origin_idx = mpv_origin_idx.saturating_sub(1);
                            } else {
                                resync_mpv_future(
                                    &mpv,
                                    &ctx,
                                    &mut queue,
                                    ci,
                                    mpv_origin_idx,
                                    &mut mpv_playlist_len,
                                );
                            }
                        }
                        let snap = ctx.update_state_sync(|s| {
                            s.current_index = next_ci;
                            s.queue = queue.clone();
                        });
                        ctx.emit_state(&snap);
                    }
                    AudioCommand::ReorderQueueItem { from, to } => {
                        let current_idx = ctx.state.blocking_read().current_index;
                        let changed =
                            crate::audio_engine::apply_queue_reorder(&mut queue, current_idx, from, to);
                        if !changed {
                            continue;
                        }
                        if let Some(ci) = current_idx {
                            resync_mpv_future(
                                &mpv,
                                &ctx,
                                &mut queue,
                                ci,
                                mpv_origin_idx,
                                &mut mpv_playlist_len,
                            );
                        }
                        let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                        ctx.emit_state(&snap);
                    }
                    AudioCommand::ClearUpcoming => {
                        let current_idx = ctx.state.blocking_read().current_index;
                        if let Some(ci) = current_idx {
                            queue.truncate(ci + 1);
                            resync_mpv_future(
                                &mpv,
                                &ctx,
                                &mut queue,
                                ci,
                                mpv_origin_idx,
                                &mut mpv_playlist_len,
                            );
                        } else {
                            queue.clear();
                        }
                        let snap = ctx.update_state_sync(|s| s.queue = queue.clone());
                        ctx.emit_state(&snap);
                    }
                    AudioCommand::Play => {
                        let (status, cur_idx) = {
                            let s = ctx.state.blocking_read();
                            (s.status, s.current_index)
                        };
                        if status == PlaybackStatus::Stopped && !queue.is_empty() {
                            let idx = cur_idx.unwrap_or(0).min(queue.len() - 1);
                            mpv_origin_idx = idx;
                            last_mpv_pos = 0;
                            load_and_play_from(&mpv, &mut ctx, &mut queue, idx, &mut mpv_playlist_len);
                        } else {
                            let _ = mpv.set_property("pause", false);
                        }
                    }
                    AudioCommand::Pause => {
                        let _ = mpv.set_property("pause", true);
                    }
                    AudioCommand::TogglePause => {
                        let (status, cur_idx) = {
                            let s = ctx.state.blocking_read();
                            (s.status, s.current_index)
                        };
                        if status == PlaybackStatus::Stopped && !queue.is_empty() {
                            let idx = cur_idx.unwrap_or(0).min(queue.len() - 1);
                            mpv_origin_idx = idx;
                            last_mpv_pos = 0;
                            load_and_play_from(&mpv, &mut ctx, &mut queue, idx, &mut mpv_playlist_len);
                        } else {
                            let paused = mpv.get_property::<bool>("pause").unwrap_or(true);
                            let _ = mpv.set_property("pause", !paused);
                        }
                    }
                    AudioCommand::Stop => {
                        let _ = mpv.command("stop", &[]);
                        mpv_playlist_len = 0;
                        last_mpv_pos = -1;
                        let snap = ctx.update_state_sync(|s| {
                            s.status = PlaybackStatus::Stopped;
                            s.position_ms = 0;
                        });
                        ctx.emit_state(&snap);
                        ctx.report_timeline(&snap);
                    }
                    AudioCommand::Next => {
                        let current_idx = ctx.state.blocking_read().current_index;
                        if let Some(ci) = current_idx {
                            if ci + 1 < queue.len() {
                                let mpv_rel = (ci + 1).saturating_sub(mpv_origin_idx);
                                if mpv_rel < mpv_playlist_len {
                                    let _ = mpv.command("playlist-next", &[]);
                                } else {
                                    mpv_origin_idx = ci + 1;
                                    last_mpv_pos = 0;
                                    load_and_play_from(
                                        &mpv,
                                        &mut ctx,
                                        &mut queue,
                                        ci + 1,
                                        &mut mpv_playlist_len,
                                    );
                                }
                            }
                        }
                    }
                    AudioCommand::Prev => {
                        let (current_idx, pos_ms) = {
                            let s = ctx.state.blocking_read();
                            (s.current_index, s.position_ms)
                        };
                        if pos_ms > 3000 {
                            let _ = mpv.command("seek", &["0", "absolute"]);
                            ctx.emit_seeked(0);
                        } else if let Some(ci) = current_idx {
                            if ci > 0 {
                                let target = ci - 1;
                                mpv_origin_idx = target;
                                last_mpv_pos = 0;
                                load_and_play_from(
                                    &mpv,
                                    &mut ctx,
                                    &mut queue,
                                    target,
                                    &mut mpv_playlist_len,
                                );
                            } else {
                                let _ = mpv.command("seek", &["0", "absolute"]);
                            }
                        }
                    }
                    AudioCommand::SeekSecs(secs) => {
                        let target = secs.max(0.0);
                        let _ = mpv.command("seek", &[&format!("{target:.3}"), "absolute"]);
                        let pos_ms = (target * 1000.0) as u64;
                        let snap = ctx.update_state_sync(|s| s.position_ms = pos_ms);
                        ctx.emit_progress(&snap, true);
                        ctx.emit_seeked(pos_ms);
                    }
                    AudioCommand::SetVolume(vol) => {
                        let clamped = vol.clamp(0.0, 100.0);
                        let _ = mpv.set_property("volume", clamped);
                        ctx.save_volume(clamped);
                        let snap = ctx.update_state_sync(|s| s.volume = clamped);
                        ctx.emit_state(&snap);
                    }
                    AudioCommand::JumpTo(index) => {
                        if index < queue.len() {
                            mpv_origin_idx = index;
                            last_mpv_pos = 0;
                            load_and_play_from(
                                &mpv,
                                &mut ctx,
                                &mut queue,
                                index,
                                &mut mpv_playlist_len,
                            );
                        }
                    }
                },
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    info!("Audio command channel closed, shutting down libmpv loop");
                    let _ = mpv.command("quit", &[]);
                    return;
                }
            }
        }

        // 2. Poll libmpv events (50ms timeout keeps CPU near 0% and command latency snappy)
        if let Some(ev_result) = mpv.wait_event(0.05) {
            match ev_result {
                Ok(Event::Shutdown) => {
                    info!("libmpv Shutdown event received");
                    break;
                }
                Ok(Event::PropertyChange {
                    reply_userdata,
                    change,
                    ..
                }) => match reply_userdata {
                    PROP_PAUSE => {
                        if let PropertyData::Flag(paused) = change {
                            let snap = ctx.update_state_sync(|s| {
                                if s.current_track.is_some() && s.status != PlaybackStatus::Stopped {
                                    s.status = if paused {
                                        PlaybackStatus::Paused
                                    } else {
                                        PlaybackStatus::Playing
                                    };
                                }
                            });
                            ctx.emit_state(&snap);
                            ctx.report_timeline(&snap);
                        }
                    }
                    PROP_TIME_POS => {
                        if let PropertyData::Double(secs) = change {
                            let pos_ms = (secs.max(0.0) * 1000.0) as u64;
                            let snap = ctx.update_state_sync(|s| s.position_ms = pos_ms);
                            ctx.emit_progress(&snap, false);
                        }
                    }
                    PROP_DURATION => {
                        if let PropertyData::Double(secs) = change {
                            let dur_ms = (secs.max(0.0) * 1000.0) as u64;
                            let _ = ctx.update_state_sync(|s| {
                                if dur_ms > 0 {
                                    s.duration_ms = dur_ms;
                                }
                            });
                        }
                    }
                    PROP_VOLUME => {
                        if let PropertyData::Double(vol) = change {
                            let _ = ctx.update_state_sync(|s| s.volume = vol.clamp(0.0, 100.0));
                        }
                    }
                    PROP_CACHE_DUR => {
                        if let PropertyData::Double(secs) = change {
                            let _ = ctx.update_state_sync(|s| s.cache_duration_secs = secs.max(0.0));
                        }
                    }
                    PROP_PLAYLIST_POS => {
                        if let PropertyData::Int64(mpv_pos) = change {
                            if mpv_pos >= 0 && mpv_pos != last_mpv_pos {
                                last_mpv_pos = mpv_pos;
                                let abs_idx = mpv_origin_idx + mpv_pos as usize;
                                if let Some(item) = queue.get(abs_idx) {
                                    let track: Track = item.track.clone();
                                    let source = item.source;
                                    // Keep gapless prefetch window topped up
                                    let mut abs_len = mpv_origin_idx + mpv_playlist_len;
                                    sync_gapless_window(
                                        &mpv,
                                        &ctx,
                                        &mut queue,
                                        &mut abs_len,
                                        abs_idx,
                                    );
                                    mpv_playlist_len = abs_len.saturating_sub(mpv_origin_idx);

                                    let snap = ctx.update_state_sync(|s| {
                                        s.status = PlaybackStatus::Playing;
                                        s.current_index = Some(abs_idx);
                                        s.current_track = Some(track.clone());
                                        s.current_source = Some(source);
                                        s.queue = queue.clone();
                                        s.position_ms = 0;
                                        s.duration_ms = track.duration_ms;
                                    });
                                    ctx.emit_track_changed(&snap);
                                    ctx.emit_state(&snap);
                                    ctx.report_timeline(&snap);
                                }
                            }
                        }
                    }
                    PROP_IDLE => {
                        if let PropertyData::Flag(true) = change {
                            let snap = ctx.update_state_sync(|s| {
                                s.status = PlaybackStatus::Stopped;
                                s.position_ms = 0;
                            });
                            ctx.emit_state(&snap);
                        }
                    }
                    _ => {}
                },
                Ok(Event::Seek) => {
                    if let Ok(pos) = mpv.get_property::<f64>("time-pos") {
                        let pos_ms = (pos.max(0.0) * 1000.0) as u64;
                        let snap = ctx.update_state_sync(|s| s.position_ms = pos_ms);
                        ctx.emit_progress(&snap, true);
                        ctx.emit_seeked(pos_ms);
                    }
                }
                Ok(_) => {}
                Err(err) => {
                    warn!("libmpv event error: {err}");
                }
            }
        }
    }
}

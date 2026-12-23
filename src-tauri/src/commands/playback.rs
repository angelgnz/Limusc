use tauri::State;

use crate::audio_engine::AudioCommand;
use crate::error::AppResult;
use crate::models::{PlaybackStateSnapshot, Track};
use crate::AppState;

#[tauri::command]
pub async fn play_track(
    state: State<'_, AppState>,
    track: Track,
    queue: Option<Vec<Track>>,
    start_index: Option<usize>,
) -> AppResult<()> {
    let (tracks, idx) = match queue {
        Some(list) if !list.is_empty() => (list, start_index.unwrap_or(0)),
        _ => (vec![track], 0),
    };
    state.audio.send(AudioCommand::PlayQueue {
        tracks,
        start_index: idx,
    })
}

#[tauri::command]
pub async fn play_album(
    state: State<'_, AppState>,
    album_rating_key: String,
    start_index: Option<usize>,
    shuffle: Option<bool>,
) -> AppResult<()> {
    let mut tracks = if state.hub.is_offline_only().await {
        state.db.get_downloaded_album_tracks(&album_rating_key)?
    } else {
        match state.hub.get_album_tracks(&album_rating_key).await {
            Ok(t) => t,
            Err(err) => {
                let local = state.db.get_downloaded_album_tracks(&album_rating_key)?;
                if !local.is_empty() {
                    local
                } else {
                    return Err(err);
                }
            }
        }
    };

    if shuffle.unwrap_or(false) && tracks.len() > 1 {
        // Lightweight deterministic-free Fisher-Yates using UUID entropy
        for i in (1..tracks.len()).rev() {
            let b = uuid::Uuid::new_v4().into_bytes();
            let j = (u64::from_le_bytes(b[0..8].try_into().unwrap()) as usize) % (i + 1);
            tracks.swap(i, j);
        }
    }

    state.audio.send(AudioCommand::PlayQueue {
        tracks,
        start_index: start_index.unwrap_or(0),
    })
}

#[tauri::command]
pub async fn enqueue_track(
    state: State<'_, AppState>,
    track: Track,
    play_next: Option<bool>,
) -> AppResult<()> {
    if play_next.unwrap_or(false) {
        state.audio.send(AudioCommand::EnqueueNext(track))
    } else {
        state.audio.send(AudioCommand::EnqueueAppend(track))
    }
}

#[tauri::command]
pub async fn play_playlist(
    state: State<'_, AppState>,
    playlist_rating_key: String,
    start_index: Option<usize>,
) -> AppResult<()> {
    let tracks = state.hub.get_playlist_tracks(&playlist_rating_key).await?;
    state.audio.send(AudioCommand::PlayQueue {
        tracks,
        start_index: start_index.unwrap_or(0),
    })
}

#[tauri::command]
pub async fn enqueue_tracks(
    state: State<'_, AppState>,
    tracks: Vec<Track>,
    play_next: Option<bool>,
    insert_at: Option<usize>,
) -> AppResult<()> {
    state.audio.send(AudioCommand::EnqueueTracks {
        tracks,
        play_next: play_next.unwrap_or(false),
        insert_at,
    })
}

#[tauri::command]
pub async fn enqueue_album(
    state: State<'_, AppState>,
    album_rating_key: String,
    play_next: Option<bool>,
    insert_at: Option<usize>,
) -> AppResult<()> {
    let tracks = if state.hub.is_offline_only().await {
        state.db.get_downloaded_album_tracks(&album_rating_key)?
    } else {
        match state.hub.get_album_tracks(&album_rating_key).await {
            Ok(t) => t,
            Err(err) => {
                let local = state.db.get_downloaded_album_tracks(&album_rating_key)?;
                if !local.is_empty() {
                    local
                } else {
                    return Err(err);
                }
            }
        }
    };
    state.audio.send(AudioCommand::EnqueueTracks {
        tracks,
        play_next: play_next.unwrap_or(false),
        insert_at,
    })
}

#[tauri::command]
pub async fn enqueue_playlist(
    state: State<'_, AppState>,
    playlist_rating_key: String,
    play_next: Option<bool>,
    insert_at: Option<usize>,
) -> AppResult<()> {
    let tracks = state.hub.get_playlist_tracks(&playlist_rating_key).await?;
    state.audio.send(AudioCommand::EnqueueTracks {
        tracks,
        play_next: play_next.unwrap_or(false),
        insert_at,
    })
}

#[tauri::command]
pub async fn remove_queue_item(state: State<'_, AppState>, index: usize) -> AppResult<()> {
    state.audio.send(AudioCommand::RemoveQueueItem(index))
}

#[tauri::command]
pub async fn reorder_queue_item(
    state: State<'_, AppState>,
    from: usize,
    to: usize,
) -> AppResult<()> {
    state.audio.send(AudioCommand::ReorderQueueItem { from, to })
}

#[tauri::command]
pub async fn clear_upcoming_queue(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::ClearUpcoming)
}

#[tauri::command]
pub async fn toggle_pause(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::TogglePause)
}

#[tauri::command]
pub async fn play(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::Play)
}

#[tauri::command]
pub async fn pause(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::Pause)
}

#[tauri::command]
pub async fn stop_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::Stop)
}

#[tauri::command]
pub async fn next_track(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::Next)
}

#[tauri::command]
pub async fn prev_track(state: State<'_, AppState>) -> AppResult<()> {
    state.audio.send(AudioCommand::Prev)
}

#[tauri::command]
pub async fn seek(state: State<'_, AppState>, position_secs: f64) -> AppResult<()> {
    state.audio.send(AudioCommand::SeekSecs(position_secs))
}

#[tauri::command]
pub async fn set_volume(state: State<'_, AppState>, volume: f64) -> AppResult<()> {
    state.audio.send(AudioCommand::SetVolume(volume))
}

#[tauri::command]
pub async fn jump_to_queue_index(state: State<'_, AppState>, index: usize) -> AppResult<()> {
    state.audio.send(AudioCommand::JumpTo(index))
}

#[tauri::command]
pub async fn get_playback_state(state: State<'_, AppState>) -> AppResult<PlaybackStateSnapshot> {
    Ok(state.audio.snapshot().await)
}

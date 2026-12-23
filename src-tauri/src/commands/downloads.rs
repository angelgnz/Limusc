use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::models::{Album, ConnectionStatusEvent, DiskUsageStats, DownloadedTrackRecord, Track};
use crate::AppState;

#[tauri::command]
pub async fn download_track(
    state: State<'_, AppState>,
    track: Track,
    album: Option<Album>,
) -> AppResult<()> {
    state.downloads.enqueue_track(track, album)
}

#[tauri::command]
pub async fn download_album(
    state: State<'_, AppState>,
    album: Album,
) -> AppResult<usize> {
    let tracks = state.plex.get_album_tracks(&album.rating_key).await?;
    state.downloads.enqueue_album(album, tracks)
}

#[tauri::command]
pub async fn remove_download(
    state: State<'_, AppState>,
    rating_key: String,
    is_album: Option<bool>,
) -> AppResult<u64> {
    if is_album.unwrap_or(false) {
        state.db.delete_downloaded_album(&rating_key)
    } else {
        Ok(u64::from(
            state.db.delete_downloaded_track(&rating_key)?.is_some(),
        ))
    }
}

#[tauri::command]
pub async fn list_downloads(state: State<'_, AppState>) -> AppResult<Vec<DownloadedTrackRecord>> {
    state.db.list_downloaded_tracks()
}

#[tauri::command]
pub async fn list_downloaded_albums(state: State<'_, AppState>) -> AppResult<Vec<Album>> {
    state.db.list_downloaded_albums()
}

#[tauri::command]
pub async fn get_disk_usage(state: State<'_, AppState>) -> AppResult<DiskUsageStats> {
    state.db.get_disk_usage()
}

#[tauri::command]
pub async fn set_offline_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    offline: bool,
) -> AppResult<ConnectionStatusEvent> {
    let status = state.plex.set_offline_only(offline).await?;
    let _ = app.emit("plex:connection-status", &status);
    Ok(status)
}

#[tauri::command]
pub async fn get_offline_mode(state: State<'_, AppState>) -> AppResult<bool> {
    Ok(state.plex.is_offline_only().await)
}

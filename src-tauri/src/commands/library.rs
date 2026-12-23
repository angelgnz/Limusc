use tauri::State;

use crate::error::AppResult;
use crate::models::{Album, Artist, Playlist, SearchResults, Track};
use crate::AppState;

#[tauri::command]
pub async fn get_albums(
    state: State<'_, AppState>,
    artist_rating_key: Option<String>,
) -> AppResult<Vec<Album>> {
    if state.plex.is_offline_only().await {
        let mut albums = state.db.list_downloaded_albums()?;
        if let Some(ref ak) = artist_rating_key {
            albums.retain(|a| a.artist_rating_key.as_deref() == Some(ak.as_str()));
        }
        return Ok(albums);
    }

    match state.plex.get_albums(artist_rating_key.as_deref()).await {
        Ok(albums) => Ok(albums),
        Err(err) => {
            // Fallback to local SQLite albums if server is temporarily unreachable
            let local = state.db.list_downloaded_albums()?;
            if !local.is_empty() && artist_rating_key.is_none() {
                Ok(local)
            } else {
                Err(err)
            }
        }
    }
}

#[tauri::command]
pub async fn get_album_tracks(
    state: State<'_, AppState>,
    album_rating_key: String,
) -> AppResult<Vec<Track>> {
    if state.plex.is_offline_only().await {
        return state.db.get_downloaded_album_tracks(&album_rating_key);
    }

    match state.plex.get_album_tracks(&album_rating_key).await {
        Ok(tracks) => Ok(tracks),
        Err(err) => {
            let local = state.db.get_downloaded_album_tracks(&album_rating_key)?;
            if !local.is_empty() {
                Ok(local)
            } else {
                Err(err)
            }
        }
    }
}

#[tauri::command]
pub async fn get_artists(state: State<'_, AppState>) -> AppResult<Vec<Artist>> {
    if state.plex.is_offline_only().await {
        let albums = state.db.list_downloaded_albums()?;
        let mut artists: Vec<Artist> = Vec::new();
        for a in albums {
            let key = a
                .artist_rating_key
                .unwrap_or_else(|| format!("local-artist-{}", a.artist_name));
            if let Some(existing) = artists.iter_mut().find(|it| it.rating_key == key) {
                existing.album_count = Some(existing.album_count.unwrap_or(0) + 1);
            } else {
                artists.push(Artist {
                    rating_key: key,
                    title: a.artist_name,
                    thumb_key: a.thumb_key,
                    summary: None,
                    album_count: Some(1),
                });
            }
        }
        return Ok(artists);
    }
    state.plex.get_artists().await
}

#[tauri::command]
pub async fn get_playlists(state: State<'_, AppState>) -> AppResult<Vec<Playlist>> {
    if state.plex.is_offline_only().await {
        return Ok(Vec::new());
    }
    state.plex.get_playlists().await
}

#[tauri::command]
pub async fn get_playlist_tracks(
    state: State<'_, AppState>,
    playlist_rating_key: String,
) -> AppResult<Vec<Track>> {
    state.plex.get_playlist_tracks(&playlist_rating_key).await
}

#[tauri::command]
pub async fn search_library(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<SearchResults> {
    if state.plex.is_offline_only().await {
        let q = query.trim().to_lowercase();
        let albums: Vec<Album> = state
            .db
            .list_downloaded_albums()?
            .into_iter()
            .filter(|a| {
                a.title.to_lowercase().contains(&q) || a.artist_name.to_lowercase().contains(&q)
            })
            .collect();
        let tracks = state.db.search_offline_tracks(&query)?;
        return Ok(SearchResults {
            artists: Vec::new(),
            albums,
            tracks,
            playlists: Vec::new(),
        });
    }
    state.plex.search(&query).await
}

#[tauri::command]
pub async fn get_cover_path(
    state: State<'_, AppState>,
    thumb_key: String,
    size: Option<u32>,
) -> AppResult<String> {
    let target_size = size.unwrap_or(400).clamp(64, 1024);
    if state.plex.is_offline_only().await {
        if let Some(cached) = state.db.get_cached_cover(&thumb_key)? {
            return Ok(cached);
        }
        return Err(crate::error::AppError::OfflineTrackUnavailable(
            "Carátula no cacheada".into(),
        ));
    }
    state
        .downloads
        .get_or_fetch_cover(&thumb_key, target_size)
        .await
}

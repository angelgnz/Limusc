use tauri::State;

use crate::error::AppResult;
use crate::models::{Album, Artist, CoverAsset, MediaProvider, Playlist, SearchResults, Track};
use crate::AppState;

#[tauri::command]
pub async fn get_albums(
    state: State<'_, AppState>,
    artist_rating_key: Option<String>,
    provider: Option<MediaProvider>,
) -> AppResult<Vec<Album>> {
    if state.hub.is_offline_only().await {
        let mut albums = state.db.list_downloaded_albums()?;
        if let Some(p) = provider {
            albums.retain(|a| a.provider == p);
        }
        if let Some(ref ak) = artist_rating_key {
            albums.retain(|a| {
                if a.artist_rating_key.as_deref() == Some(ak.as_str()) {
                    return true;
                }
                let fallback_key = format!("local-artist-{}-{}", a.provider, a.artist_name);
                fallback_key == *ak
            });
        }
        return Ok(albums);
    }

    match state
        .hub
        .get_albums(provider, artist_rating_key.as_deref())
        .await
    {
        Ok(albums) => Ok(albums),
        Err(err) => {
            let mut local = state.db.list_downloaded_albums()?;
            if let Some(p) = provider {
                local.retain(|a| a.provider == p);
            }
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
    if state.hub.is_offline_only().await {
        return state.db.get_downloaded_album_tracks(&album_rating_key);
    }

    match state.hub.get_album_tracks(&album_rating_key).await {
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
pub async fn get_artists(
    state: State<'_, AppState>,
    provider: Option<MediaProvider>,
) -> AppResult<Vec<Artist>> {
    if state.hub.is_offline_only().await {
        let mut albums = state.db.list_downloaded_albums()?;
        if let Some(p) = provider {
            albums.retain(|a| a.provider == p);
        }
        let mut artists: Vec<Artist> = Vec::new();
        for a in albums {
            let key = a
                .artist_rating_key
                .unwrap_or_else(|| format!("local-artist-{}-{}", a.provider, a.artist_name));
            if let Some(existing) = artists.iter_mut().find(|it| it.rating_key == key) {
                existing.album_count = Some(existing.album_count.unwrap_or(0) + 1);
            } else {
                artists.push(Artist {
                    provider: a.provider,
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
    state.hub.get_artists(provider).await
}

#[tauri::command]
pub async fn get_playlists(
    state: State<'_, AppState>,
    provider: Option<MediaProvider>,
) -> AppResult<Vec<Playlist>> {
    if state.hub.is_offline_only().await {
        return Ok(Vec::new());
    }
    state.hub.get_playlists(provider).await
}

#[tauri::command]
pub async fn get_playlist_tracks(
    state: State<'_, AppState>,
    playlist_rating_key: String,
) -> AppResult<Vec<Track>> {
    state.hub.get_playlist_tracks(&playlist_rating_key).await
}

#[tauri::command]
pub async fn search_library(
    state: State<'_, AppState>,
    query: String,
    provider: Option<MediaProvider>,
) -> AppResult<SearchResults> {
    if state.hub.is_offline_only().await {
        let q = query.trim().to_lowercase();
        let all_local_albums = state.db.list_downloaded_albums()?;
        let mut artists: Vec<Artist> = Vec::new();
        for a in &all_local_albums {
            if provider.map(|p| a.provider == p).unwrap_or(true)
                && a.artist_name.to_lowercase().contains(&q)
            {
                let key = a
                    .artist_rating_key
                    .clone()
                    .unwrap_or_else(|| format!("local-artist-{}-{}", a.provider, a.artist_name));
                if let Some(existing) = artists.iter_mut().find(|it| it.rating_key == key) {
                    existing.album_count = Some(existing.album_count.unwrap_or(0) + 1);
                } else {
                    artists.push(Artist {
                        provider: a.provider,
                        rating_key: key,
                        title: a.artist_name.clone(),
                        thumb_key: a.thumb_key.clone(),
                        summary: None,
                        album_count: Some(1),
                    });
                }
            }
        }
        let albums: Vec<Album> = all_local_albums
            .into_iter()
            .filter(|a| {
                provider.map(|p| a.provider == p).unwrap_or(true)
                    && (a.title.to_lowercase().contains(&q)
                        || a.artist_name.to_lowercase().contains(&q))
            })
            .collect();
        let tracks = state.db.search_offline_tracks(&query, provider)?;
        return Ok(SearchResults {
            artists,
            albums,
            tracks,
            playlists: Vec::new(),
        });
    }
    state.hub.search(&query, provider).await
}

#[tauri::command]
pub async fn get_cover_path(
    state: State<'_, AppState>,
    thumb_key: String,
    size: Option<u32>,
) -> AppResult<CoverAsset> {
    let target_size = size.unwrap_or(240).clamp(64, 1024);
    if state.hub.is_offline_only().await {
        let db = state.db.clone();
        let key = thumb_key.clone();
        let cached = tokio::task::spawn_blocking(move || {
            let sized_key = crate::download_manager::cover_cache_key(&key, target_size);
            if let Some((path, placeholder)) = db.get_cached_cover_entry(&sized_key)? {
                return Ok::<_, crate::error::AppError>(Some(CoverAsset { path, placeholder }));
            }
            if target_size > 256 {
                if let Some((path, placeholder)) = db.get_cached_cover_entry(&key)? {
                    return Ok(Some(CoverAsset { path, placeholder }));
                }
            }
            Ok(None)
        })
        .await
        .map_err(|e| crate::error::AppError::Download(e.to_string()))??;
        if let Some(asset) = cached {
            return Ok(asset);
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

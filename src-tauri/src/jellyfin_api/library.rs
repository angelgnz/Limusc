use std::collections::HashMap;

use serde::Deserialize;

use crate::error::AppResult;
use crate::jellyfin_api::JellyfinClient;
use crate::models::{
    jf_key, jf_thumb_key, Album, Artist, AudioSpecs, MediaProvider, Playlist, SearchResults, Track,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ItemsResponse {
    #[serde(default)]
    items: Vec<JfItem>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JfItem {
    id: String,
    name: Option<String>,
    #[serde(rename = "Type")]
    item_type: Option<String>,
    media_type: Option<String>,
    overview: Option<String>,
    production_year: Option<u32>,
    index_number: Option<u32>,
    parent_index_number: Option<u32>,
    run_time_ticks: Option<u64>,
    album: Option<String>,
    album_id: Option<String>,
    album_artist: Option<String>,
    #[serde(default)]
    album_artists: Vec<JfNameId>,
    #[serde(default)]
    artists: Vec<String>,
    #[serde(default)]
    artist_items: Vec<JfNameId>,
    child_count: Option<u32>,
    song_count: Option<u32>,
    #[serde(default)]
    image_tags: HashMap<String, String>,
    album_primary_image_tag: Option<String>,
    #[serde(default)]
    media_sources: Vec<JfMediaSource>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JfNameId {
    id: String,
    #[allow(dead_code)]
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JfMediaSource {
    container: Option<String>,
    size: Option<u64>,
    bitrate: Option<u32>,
    #[serde(default)]
    media_streams: Vec<JfMediaStream>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JfMediaStream {
    #[serde(rename = "Type")]
    stream_type: Option<String>,
    codec: Option<String>,
    bit_depth: Option<u32>,
    sample_rate: Option<u32>,
    bit_rate: Option<u32>,
    channels: Option<u32>,
}

impl JellyfinClient {
    pub async fn get_albums(&self, artist_raw_id: Option<&str>) -> AppResult<Vec<Album>> {
        let (_, _, user_id) = self.active_endpoint().await?;
        let mut path = format!(
            "/Users/{user_id}/Items?IncludeItemTypes=MusicAlbum&Recursive=true&SortBy=DateCreated,SortName&SortOrder=Descending&Limit=250"
        );
        if let Some(artist_id) = artist_raw_id {
            path.push_str(&format!("&AlbumArtistIds={}", urlencoding::encode(artist_id)));
        }

        let resp: ItemsResponse = self.get_json(&path).await?;
        let db = self.db();
        let cover_map = db.load_cover_cache_map().unwrap_or_default();
        let albums = resp
            .items
            .into_iter()
            .map(|it| {
                let rating_key = jf_key(&it.id);
                let downloaded_count = db.count_downloaded_tracks_for_album(&rating_key).unwrap_or(0);
                let thumb_key = if it.image_tags.contains_key("Primary") {
                    Some(jf_thumb_key(&it.id))
                } else {
                    None
                };
                let cached_entry = thumb_key.as_deref().and_then(|t| cover_map.get(t));
                let cover_path = db
                    .get_album_cover_path(&rating_key)
                    .ok()
                    .flatten()
                    .or_else(|| {
                        cached_entry.and_then(|(p, _)| {
                            std::path::Path::new(p).exists().then(|| p.clone())
                        })
                    });
                let cover_placeholder = cached_entry.and_then(|(_, ph)| ph.clone());
                let leaf_count = it.child_count.or(it.song_count).unwrap_or(0);
                let is_downloaded =
                    downloaded_count > 0 && (leaf_count == 0 || downloaded_count >= leaf_count);
                let artist_rating_key = it
                    .album_artists
                    .first()
                    .or_else(|| it.artist_items.first())
                    .map(|a| jf_key(&a.id));
                let artist_name = it
                    .album_artist
                    .or_else(|| it.artists.first().cloned())
                    .unwrap_or_else(|| "Artista desconocido".into());

                Album {
                    provider: MediaProvider::Jellyfin,
                    rating_key,
                    artist_rating_key,
                    artist_name,
                    title: it.name.unwrap_or_else(|| "Álbum sin título".into()),
                    year: it.production_year,
                    thumb_key,
                    cover_path,
                    cover_placeholder,
                    leaf_count,
                    downloaded_count,
                    is_downloaded,
                    codec_summary: None,
                }
            })
            .collect();
        Ok(albums)
    }

    pub async fn get_album_tracks(&self, album_raw_id: &str) -> AppResult<Vec<Track>> {
        let (_, _, user_id) = self.active_endpoint().await?;
        let path = format!(
            "/Users/{user_id}/Items?ParentId={}&IncludeItemTypes=Audio&Recursive=true&SortBy=ParentIndexNumber,IndexNumber,SortName&Fields=MediaSources",
            urlencoding::encode(album_raw_id)
        );
        let resp: ItemsResponse = self.get_json(&path).await?;
        Ok(self.hydrate_tracks(resp.items))
    }

    pub async fn get_artists(&self) -> AppResult<Vec<Artist>> {
        let (_, _, user_id) = self.active_endpoint().await?;
        let path = format!(
            "/Artists/AlbumArtists?UserId={user_id}&SortBy=SortName&SortOrder=Ascending&Limit=250"
        );
        let resp: ItemsResponse = self.get_json(&path).await?;
        let artists = resp
            .items
            .into_iter()
            .map(|it| Artist {
                provider: MediaProvider::Jellyfin,
                rating_key: jf_key(&it.id),
                title: it.name.unwrap_or_else(|| "Sin nombre".into()),
                thumb_key: if it.image_tags.contains_key("Primary") {
                    Some(jf_thumb_key(&it.id))
                } else {
                    None
                },
                summary: it.overview,
                album_count: it.child_count,
            })
            .collect();
        Ok(artists)
    }

    pub async fn get_playlists(&self) -> AppResult<Vec<Playlist>> {
        let (_, _, user_id) = self.active_endpoint().await?;
        let path = format!(
            "/Users/{user_id}/Items?IncludeItemTypes=Playlist&Recursive=true&SortBy=SortName&SortOrder=Ascending"
        );
        let resp: ItemsResponse = self.get_json(&path).await?;
        let playlists = resp
            .items
            .into_iter()
            .filter(|it| {
                it.media_type
                    .as_deref()
                    .map(|m| m.eq_ignore_ascii_case("Audio") || m.eq_ignore_ascii_case("Unknown"))
                    .unwrap_or(true)
            })
            .map(|it| Playlist {
                provider: MediaProvider::Jellyfin,
                rating_key: jf_key(&it.id),
                title: it.name.unwrap_or_else(|| "Playlist".into()),
                leaf_count: it.child_count.unwrap_or(0),
                duration_ms: it.run_time_ticks.unwrap_or(0) / 10_000,
                thumb_key: if it.image_tags.contains_key("Primary") {
                    Some(jf_thumb_key(&it.id))
                } else {
                    None
                },
                smart: false,
            })
            .collect();
        Ok(playlists)
    }

    pub async fn get_playlist_tracks(&self, playlist_raw_id: &str) -> AppResult<Vec<Track>> {
        let (_, _, user_id) = self.active_endpoint().await?;
        let path = format!(
            "/Playlists/{}/Items?UserId={user_id}&Fields=MediaSources",
            urlencoding::encode(playlist_raw_id)
        );
        let resp: ItemsResponse = self.get_json(&path).await?;
        Ok(self.hydrate_tracks(resp.items))
    }

    pub async fn search(&self, query: &str) -> AppResult<SearchResults> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(SearchResults::default());
        }
        let (_, _, user_id) = self.active_endpoint().await?;
        let path = format!(
            "/Users/{user_id}/Items?SearchTerm={}&IncludeItemTypes=MusicArtist,MusicAlbum,Audio,Playlist&Recursive=true&Fields=MediaSources&Limit=30",
            urlencoding::encode(trimmed)
        );
        let resp: ItemsResponse = self.get_json(&path).await?;
        let mut results = SearchResults::default();
        let db = self.db();
        let mut raw_tracks = Vec::new();

        for it in resp.items {
            match it.item_type.as_deref() {
                Some("MusicArtist") => {
                    results.artists.push(Artist {
                        provider: MediaProvider::Jellyfin,
                        rating_key: jf_key(&it.id),
                        title: it.name.unwrap_or_default(),
                        thumb_key: if it.image_tags.contains_key("Primary") {
                            Some(jf_thumb_key(&it.id))
                        } else {
                            None
                        },
                        summary: it.overview,
                        album_count: it.child_count,
                    });
                }
                Some("MusicAlbum") => {
                    let rating_key = jf_key(&it.id);
                    let downloaded_count =
                        db.count_downloaded_tracks_for_album(&rating_key).unwrap_or(0);
                    let leaf_count = it.child_count.or(it.song_count).unwrap_or(0);
                    let thumb_key = if it.image_tags.contains_key("Primary") {
                        Some(jf_thumb_key(&it.id))
                    } else {
                        None
                    };
                    let cached_entry = thumb_key
                        .as_deref()
                        .and_then(|t| db.get_cached_cover_entry(t).ok().flatten());
                    let cover_path = db
                        .get_album_cover_path(&rating_key)
                        .ok()
                        .flatten()
                        .or_else(|| cached_entry.as_ref().map(|(p, _)| p.clone()));
                    let cover_placeholder = cached_entry.and_then(|(_, ph)| ph);
                    results.albums.push(Album {
                        provider: MediaProvider::Jellyfin,
                        rating_key,
                        artist_rating_key: it
                            .album_artists
                            .first()
                            .or_else(|| it.artist_items.first())
                            .map(|a| jf_key(&a.id)),
                        artist_name: it
                            .album_artist
                            .or_else(|| it.artists.first().cloned())
                            .unwrap_or_default(),
                        title: it.name.unwrap_or_default(),
                        year: it.production_year,
                        thumb_key,
                        cover_path,
                        cover_placeholder,
                        leaf_count,
                        downloaded_count,
                        is_downloaded: downloaded_count > 0
                            && downloaded_count >= leaf_count.max(1),
                        codec_summary: None,
                    });
                }
                Some("Audio") => raw_tracks.push(it),
                Some("Playlist") => {
                    results.playlists.push(Playlist {
                        provider: MediaProvider::Jellyfin,
                        rating_key: jf_key(&it.id),
                        title: it.name.unwrap_or_default(),
                        leaf_count: it.child_count.unwrap_or(0),
                        duration_ms: it.run_time_ticks.unwrap_or(0) / 10_000,
                        thumb_key: if it.image_tags.contains_key("Primary") {
                            Some(jf_thumb_key(&it.id))
                        } else {
                            None
                        },
                        smart: false,
                    });
                }
                _ => {}
            }
        }
        results.tracks = self.hydrate_tracks(raw_tracks);
        Ok(results)
    }

    fn hydrate_tracks(&self, items: Vec<JfItem>) -> Vec<Track> {
        let db = self.db();
        items
            .into_iter()
            .map(|it| {
                let rating_key = jf_key(&it.id);
                let first_source = it.media_sources.first();
                let audio_stream = first_source.and_then(|s| {
                    s.media_streams
                        .iter()
                        .find(|st| st.stream_type.as_deref() == Some("Audio"))
                        .or_else(|| s.media_streams.first())
                });

                let codec = audio_stream
                    .and_then(|s| s.codec.clone())
                    .or_else(|| first_source.and_then(|s| s.container.clone()))
                    .unwrap_or_else(|| "audio".into());
                let bitrate_kbps = audio_stream
                    .and_then(|s| s.bit_rate)
                    .or_else(|| first_source.and_then(|s| s.bitrate))
                    .map(|bps| bps / 1000);
                let specs = AudioSpecs {
                    codec,
                    bitrate_kbps,
                    bit_depth: audio_stream.and_then(|s| s.bit_depth),
                    sample_rate_hz: audio_stream.and_then(|s| s.sample_rate),
                    channels: audio_stream.and_then(|s| s.channels),
                    container: first_source.and_then(|s| s.container.clone()),
                };
                let file_size_bytes = first_source.and_then(|s| s.size);

                let local_rec = db.get_downloaded_track(&rating_key).ok().flatten();
                let is_local = local_rec
                    .as_ref()
                    .map(|r| std::path::Path::new(&r.local_path).exists())
                    .unwrap_or(false);
                let local_path = if is_local {
                    local_rec.as_ref().map(|r| r.local_path.clone())
                } else {
                    None
                };

                let thumb_key = if it.image_tags.contains_key("Primary") {
                    Some(jf_thumb_key(&it.id))
                } else if it.album_primary_image_tag.is_some() {
                    it.album_id.as_deref().map(jf_thumb_key)
                } else {
                    None
                };
                let cover_path = local_rec.and_then(|r| r.cover_path).or_else(|| {
                    thumb_key
                        .as_deref()
                        .and_then(|t| db.get_cached_cover(t).ok().flatten())
                });

                Track {
                    provider: MediaProvider::Jellyfin,
                    rating_key,
                    key: format!("/Items/{}", it.id),
                    album_rating_key: it.album_id.as_deref().map(jf_key),
                    artist_rating_key: it
                        .album_artists
                        .first()
                        .or_else(|| it.artist_items.first())
                        .map(|a| jf_key(&a.id)),
                    title: it.name.unwrap_or_else(|| "Pista sin título".into()),
                    artist_name: it
                        .artists
                        .first()
                        .cloned()
                        .or(it.album_artist)
                        .unwrap_or_else(|| "Artista desconocido".into()),
                    album_title: it.album.unwrap_or_else(|| "Álbum".into()),
                    track_index: it.index_number,
                    disc_index: it.parent_index_number,
                    duration_ms: it.run_time_ticks.unwrap_or(0) / 10_000,
                    thumb_key,
                    part_key: format!("/Audio/{}/stream?static=true", it.id),
                    file_size_bytes,
                    specs,
                    is_local,
                    local_path,
                    cover_path,
                }
            })
            .collect()
    }
}

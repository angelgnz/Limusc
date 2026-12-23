use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::models::{Album, Artist, AudioSpecs, MediaProvider, MusicSection, Playlist, SearchResults, Track};
use crate::plex_api::PlexClient;

#[derive(Debug, Deserialize)]
struct MediaContainerWrapper<T> {
    #[serde(rename = "MediaContainer")]
    media_container: T,
}

#[derive(Debug, Deserialize)]
struct DirectoryContainer {
    #[serde(rename = "Directory", default)]
    directory: Vec<PlexDirectory>,
}

#[derive(Debug, Deserialize)]
struct PlexDirectory {
    key: String,
    title: String,
    #[serde(rename = "type")]
    dir_type: String,
}

#[derive(Debug, Deserialize)]
struct MetadataContainer {
    #[serde(rename = "Metadata", default)]
    metadata: Vec<PlexMetadata>,
}

#[derive(Debug, Deserialize)]
struct HubContainer {
    #[serde(rename = "Hub", default)]
    hub: Vec<PlexHub>,
}

#[derive(Debug, Deserialize)]
struct PlexHub {
    #[serde(rename = "type")]
    hub_type: Option<String>,
    #[serde(rename = "Metadata", default)]
    metadata: Vec<PlexMetadata>,
}

#[derive(Debug, Clone, Deserialize)]
struct PlexMetadata {
    #[serde(rename = "ratingKey")]
    rating_key: String,
    key: Option<String>,
    #[serde(rename = "type")]
    item_type: Option<String>,
    title: Option<String>,
    #[serde(rename = "parentTitle")]
    parent_title: Option<String>,
    #[serde(rename = "grandparentTitle")]
    grandparent_title: Option<String>,
    #[serde(rename = "parentRatingKey")]
    parent_rating_key: Option<String>,
    #[serde(rename = "grandparentRatingKey")]
    grandparent_rating_key: Option<String>,
    #[serde(rename = "originalTitle")]
    original_title: Option<String>,
    year: Option<u32>,
    index: Option<u32>,
    #[serde(rename = "parentIndex")]
    parent_index: Option<u32>,
    duration: Option<u64>,
    thumb: Option<String>,
    #[serde(rename = "parentThumb")]
    parent_thumb: Option<String>,
    summary: Option<String>,
    #[serde(rename = "leafCount")]
    leaf_count: Option<u32>,
    #[serde(rename = "childCount")]
    child_count: Option<u32>,
    smart: Option<bool>,
    #[serde(rename = "Media", default)]
    media: Vec<PlexMedia>,
}

#[derive(Debug, Clone, Deserialize)]
struct PlexMedia {
    #[serde(rename = "audioCodec")]
    audio_codec: Option<String>,
    bitrate: Option<u32>,
    #[serde(rename = "audioChannels")]
    audio_channels: Option<u32>,
    container: Option<String>,
    #[serde(rename = "Part", default)]
    part: Vec<PlexPart>,
}

#[derive(Debug, Clone, Deserialize)]
struct PlexPart {
    key: String,
    size: Option<u64>,
    container: Option<String>,
    #[serde(rename = "Stream", default)]
    stream: Vec<PlexStream>,
}

#[derive(Debug, Clone, Deserialize)]
struct PlexStream {
    #[serde(rename = "streamType")]
    stream_type: Option<u32>,
    codec: Option<String>,
    #[serde(rename = "bitDepth")]
    bit_depth: Option<u32>,
    #[serde(rename = "samplingRate")]
    sampling_rate: Option<u32>,
    channels: Option<u32>,
    bitrate: Option<u32>,
}

impl PlexClient {
    pub async fn discover_music_section(&self) -> AppResult<MusicSection> {
        let resp: MediaContainerWrapper<DirectoryContainer> =
            self.get_json("/library/sections").await?;
        let section = resp
            .media_container
            .directory
            .into_iter()
            .find(|d| d.dir_type == "artist")
            .ok_or_else(|| AppError::Plex("No se encontró ninguna biblioteca de música".into()))?;

        self.set_music_section_key(section.key.clone()).await?;
        Ok(MusicSection {
            key: section.key,
            title: section.title,
            section_type: section.dir_type,
        })
    }

    pub async fn get_albums(&self, artist_rating_key: Option<&str>) -> AppResult<Vec<Album>> {
        let path = if let Some(artist_key) = artist_rating_key {
            format!("/library/metadata/{artist_key}/children")
        } else {
            let section_key = self.music_section_key().await?;
            format!("/library/sections/{section_key}/all?type=9&sort=addedAt:desc&X-Plex-Container-Start=0&X-Plex-Container-Size=200")
        };

        let resp: MediaContainerWrapper<MetadataContainer> = self.get_json(&path).await?;
        let db = self.db();
        let cover_map = db.load_cover_cache_map().unwrap_or_default();
        let albums = resp
            .media_container
            .metadata
            .into_iter()
            .map(|m| {
                let downloaded_count = db
                    .count_downloaded_tracks_for_album(&m.rating_key)
                    .unwrap_or(0);
                let cached_entry = m.thumb.as_deref().and_then(|t| cover_map.get(t));
                let cover_path = db
                    .get_album_cover_path(&m.rating_key)
                    .ok()
                    .flatten()
                    .or_else(|| {
                        cached_entry.and_then(|(p, _)| {
                            std::path::Path::new(p).exists().then(|| p.clone())
                        })
                    });
                let cover_placeholder = cached_entry.and_then(|(_, ph)| ph.clone());
                let leaf_count = m.leaf_count.unwrap_or(0);
                let is_downloaded = downloaded_count > 0 && (leaf_count == 0 || downloaded_count >= leaf_count);
                let codec_summary = extract_specs(&m).map(|s| format_codec_summary(&s));

                Album {
                    provider: MediaProvider::Plex,
                    rating_key: m.rating_key,
                    artist_rating_key: m.parent_rating_key,
                    artist_name: m.parent_title.unwrap_or_else(|| "Artista desconocido".into()),
                    title: m.title.unwrap_or_else(|| "Álbum sin título".into()),
                    year: m.year,
                    thumb_key: m.thumb,
                    cover_path,
                    cover_placeholder,
                    leaf_count,
                    downloaded_count,
                    is_downloaded,
                    codec_summary,
                }
            })
            .collect();

        Ok(albums)
    }

    pub async fn get_album_tracks(&self, album_rating_key: &str) -> AppResult<Vec<Track>> {
        let path = format!("/library/metadata/{album_rating_key}/children");
        let resp: MediaContainerWrapper<MetadataContainer> = self.get_json(&path).await?;
        Ok(self.hydrate_tracks(resp.media_container.metadata))
    }

    pub async fn get_artists(&self) -> AppResult<Vec<Artist>> {
        let section_key = self.music_section_key().await?;
        let path = format!(
            "/library/sections/{section_key}/all?type=8&sort=titleSort:asc&X-Plex-Container-Start=0&X-Plex-Container-Size=250"
        );
        let resp: MediaContainerWrapper<MetadataContainer> = self.get_json(&path).await?;
        let artists = resp
            .media_container
            .metadata
            .into_iter()
            .map(|m| Artist {
                provider: MediaProvider::Plex,
                rating_key: m.rating_key,
                title: m.title.unwrap_or_else(|| "Sin nombre".into()),
                thumb_key: m.thumb,
                summary: m.summary,
                album_count: m.child_count.or(m.leaf_count),
            })
            .collect();
        Ok(artists)
    }

    pub async fn get_playlists(&self) -> AppResult<Vec<Playlist>> {
        let path = "/playlists?playlistType=audio";
        let resp: MediaContainerWrapper<MetadataContainer> = self.get_json(path).await?;
        let playlists = resp
            .media_container
            .metadata
            .into_iter()
            .map(|m| Playlist {
                provider: MediaProvider::Plex,
                rating_key: m.rating_key,
                title: m.title.unwrap_or_else(|| "Playlist".into()),
                leaf_count: m.leaf_count.unwrap_or(0),
                duration_ms: m.duration.unwrap_or(0),
                thumb_key: m.thumb,
                smart: m.smart.unwrap_or(false),
            })
            .collect();
        Ok(playlists)
    }

    pub async fn get_playlist_tracks(&self, playlist_rating_key: &str) -> AppResult<Vec<Track>> {
        let path = format!("/playlists/{playlist_rating_key}/items");
        let resp: MediaContainerWrapper<MetadataContainer> = self.get_json(&path).await?;
        Ok(self.hydrate_tracks(resp.media_container.metadata))
    }

    pub async fn search(&self, query: &str) -> AppResult<SearchResults> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(SearchResults::default());
        }
        let section_key = self.music_section_key().await.ok();
        let encoded = urlencoding::encode(trimmed);
        let path = match section_key {
            Some(sec) => format!("/hubs/search?query={encoded}&sectionId={sec}&limit=10"),
            None => format!("/hubs/search?query={encoded}&limit=10"),
        };

        let resp: MediaContainerWrapper<HubContainer> = self.get_json(&path).await?;
        let mut results = SearchResults::default();
        let db = self.db();

        for hub in resp.media_container.hub {
            match hub.hub_type.as_deref() {
                Some("artist") => {
                    for m in hub.metadata {
                        results.artists.push(Artist {
                            provider: MediaProvider::Plex,
                            rating_key: m.rating_key,
                            title: m.title.unwrap_or_default(),
                            thumb_key: m.thumb,
                            summary: m.summary,
                            album_count: m.child_count.or(m.leaf_count),
                        });
                    }
                }
                Some("album") => {
                    for m in hub.metadata {
                        let downloaded_count = db
                            .count_downloaded_tracks_for_album(&m.rating_key)
                            .unwrap_or(0);
                        let leaf_count = m.leaf_count.unwrap_or(0);
                        let cached_entry = m
                            .thumb
                            .as_deref()
                            .and_then(|t| db.get_cached_cover_entry(t).ok().flatten());
                        let cover_path = db
                            .get_album_cover_path(&m.rating_key)
                            .ok()
                            .flatten()
                            .or_else(|| cached_entry.as_ref().map(|(p, _)| p.clone()));
                        let cover_placeholder = cached_entry.and_then(|(_, ph)| ph);
                        results.albums.push(Album {
                            provider: MediaProvider::Plex,
                            rating_key: m.rating_key,
                            artist_rating_key: m.parent_rating_key,
                            artist_name: m.parent_title.unwrap_or_default(),
                            title: m.title.unwrap_or_default(),
                            year: m.year,
                            thumb_key: m.thumb,
                            cover_path,
                            cover_placeholder,
                            leaf_count,
                            downloaded_count,
                            is_downloaded: downloaded_count > 0 && downloaded_count >= leaf_count.max(1),
                            codec_summary: None,
                        });
                    }
                }
                Some("track") => {
                    results.tracks.extend(self.hydrate_tracks(hub.metadata));
                }
                Some("playlist") => {
                    for m in hub.metadata {
                        if m.item_type.as_deref() == Some("playlist") || hub.hub_type.as_deref() == Some("playlist") {
                            results.playlists.push(Playlist {
                                provider: MediaProvider::Plex,
                                rating_key: m.rating_key,
                                title: m.title.unwrap_or_default(),
                                leaf_count: m.leaf_count.unwrap_or(0),
                                duration_ms: m.duration.unwrap_or(0),
                                thumb_key: m.thumb,
                                smart: m.smart.unwrap_or(false),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(results)
    }

    fn hydrate_tracks(&self, items: Vec<PlexMetadata>) -> Vec<Track> {
        let db = self.db();
        items
            .into_iter()
            .map(|m| {
                let first_media = m.media.first();
                let first_part = first_media.and_then(|med| med.part.first());
                let part_key = first_part.map(|p| p.key.clone()).unwrap_or_default();
                let file_size_bytes = first_part.and_then(|p| p.size);
                let specs = extract_specs(&m).unwrap_or_default();

                let local_rec = db.get_downloaded_track(&m.rating_key).ok().flatten();
                let is_local = local_rec
                    .as_ref()
                    .map(|r| std::path::Path::new(&r.local_path).exists())
                    .unwrap_or(false);
                let local_path = if is_local {
                    local_rec.as_ref().map(|r| r.local_path.clone())
                } else {
                    None
                };

                let thumb_key = m.thumb.clone().or_else(|| m.parent_thumb.clone());
                let cover_path = local_rec
                    .and_then(|r| r.cover_path)
                    .or_else(|| {
                        thumb_key
                            .as_deref()
                            .and_then(|t| db.get_cached_cover(t).ok().flatten())
                    });

                let key = m
                    .key
                    .unwrap_or_else(|| format!("/library/metadata/{}", m.rating_key));

                Track {
                    provider: MediaProvider::Plex,
                    rating_key: m.rating_key,
                    key,
                    album_rating_key: m.parent_rating_key,
                    artist_rating_key: m.grandparent_rating_key,
                    title: m.title.unwrap_or_else(|| "Pista sin título".into()),
                    artist_name: m
                        .original_title
                        .or(m.grandparent_title)
                        .unwrap_or_else(|| "Artista desconocido".into()),
                    album_title: m.parent_title.unwrap_or_else(|| "Álbum".into()),
                    track_index: m.index,
                    disc_index: m.parent_index,
                    duration_ms: m.duration.unwrap_or(0),
                    thumb_key,
                    part_key,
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

fn extract_specs(m: &PlexMetadata) -> Option<AudioSpecs> {
    let media = m.media.first()?;
    let part = media.part.first();
    let audio_stream = part
        .and_then(|p| p.stream.iter().find(|s| s.stream_type == Some(2)))
        .or_else(|| part.and_then(|p| p.stream.first()));

    let codec = media
        .audio_codec
        .clone()
        .or_else(|| audio_stream.and_then(|s| s.codec.clone()))
        .or_else(|| media.container.clone())
        .unwrap_or_else(|| "audio".to_string());

    Some(AudioSpecs {
        codec,
        bitrate_kbps: media.bitrate.or_else(|| audio_stream.and_then(|s| s.bitrate)),
        bit_depth: audio_stream.and_then(|s| s.bit_depth),
        sample_rate_hz: audio_stream.and_then(|s| s.sampling_rate),
        channels: media
            .audio_channels
            .or_else(|| audio_stream.and_then(|s| s.channels)),
        container: media
            .container
            .clone()
            .or_else(|| part.and_then(|p| p.container.clone())),
    })
}

fn format_codec_summary(specs: &AudioSpecs) -> String {
    match (specs.bit_depth, specs.sample_rate_hz) {
        (Some(bd), Some(sr)) => {
            let khz = (sr as f32 / 1000.0).round() as u32;
            format!("{} {}/{}", specs.codec.to_uppercase(), bd, khz)
        }
        _ => specs.codec.to_uppercase(),
    }
}

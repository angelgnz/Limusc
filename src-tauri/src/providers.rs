use crate::db::Database;
use crate::error::AppResult;
use crate::jellyfin_api::JellyfinClient;
use crate::models::{
    parse_provider_key, parse_thumb_key, Album, Artist, ConnectionStatusEvent, MediaProvider,
    Playlist, SearchResults, Track,
};
use crate::plex_api::PlexClient;

/// Unified facade allowing Plex and Jellyfin to stay connected simultaneously.
/// Routes every request, direct-play URL, thumbnail, and timeline report by provider.
#[derive(Clone)]
pub struct MediaHub {
    pub plex: PlexClient,
    pub jellyfin: JellyfinClient,
    pub db: Database,
}

impl MediaHub {
    pub fn new(plex: PlexClient, jellyfin: JellyfinClient, db: Database) -> Self {
        Self { plex, jellyfin, db }
    }

    pub async fn is_offline_only(&self) -> bool {
        self.plex.is_offline_only().await
    }

    pub async fn set_offline_only(&self, offline: bool) -> AppResult<ConnectionStatusEvent> {
        let _ = self.plex.set_offline_only(offline).await?;
        Ok(self.connection_status().await)
    }

    pub async fn connection_status(&self) -> ConnectionStatusEvent {
        let plex_st = self.plex.connection_status().await;
        let jf_connected = !plex_st.offline_only && self.jellyfin.is_connected().await;
        let jf_name = self.jellyfin.server_name().await;

        ConnectionStatusEvent {
            connected: !plex_st.offline_only && (plex_st.connected || jf_connected),
            plex_connected: !plex_st.offline_only && plex_st.connected,
            jellyfin_connected: jf_connected,
            server_name: plex_st.server_name,
            jellyfin_server_name: jf_name,
            is_local: plex_st.is_local,
            is_relay: plex_st.is_relay,
            offline_only: plex_st.offline_only,
            message: plex_st.message,
        }
    }

    pub async fn build_direct_play_url(&self, track: &Track) -> AppResult<String> {
        let (provider, raw_id) = parse_provider_key(&track.rating_key);
        match (track.provider, provider) {
            (MediaProvider::Jellyfin, _) | (_, MediaProvider::Jellyfin) => {
                self.jellyfin.build_direct_play_url(raw_id).await
            }
            _ => self.plex.build_direct_play_url(&track.part_key).await,
        }
    }

    pub async fn build_thumb_url(&self, thumb_key: &str, size: u32) -> AppResult<String> {
        match parse_thumb_key(thumb_key) {
            (MediaProvider::Jellyfin, raw_id) => {
                self.jellyfin.build_thumb_url(raw_id, size).await
            }
            (MediaProvider::Plex, raw_key) => self.plex.build_thumb_url(raw_key, size).await,
        }
    }

    pub async fn report_playback(&self, track: &Track, state: &str, pos_ms: u64, dur_ms: u64) {
        if self.is_offline_only().await {
            return;
        }
        let (provider, raw_id) = parse_provider_key(&track.rating_key);
        match (track.provider, provider) {
            (MediaProvider::Jellyfin, _) | (_, MediaProvider::Jellyfin) => {
                self.jellyfin.report_playback(raw_id, state, pos_ms).await;
            }
            _ => {
                self.plex
                    .report_timeline(raw_id, &track.key, state, pos_ms, dur_ms)
                    .await;
            }
        }
    }

    pub async fn get_albums(
        &self,
        provider_filter: Option<MediaProvider>,
        artist_rating_key: Option<&str>,
    ) -> AppResult<Vec<Album>> {
        if let Some(ak) = artist_rating_key {
            let (prov, raw_id) = parse_provider_key(ak);
            return match prov {
                MediaProvider::Jellyfin => self.jellyfin.get_albums(Some(raw_id)).await,
                MediaProvider::Plex => self.plex.get_albums(Some(raw_id)).await,
            };
        }

        let want_plex = matches!(provider_filter, None | Some(MediaProvider::Plex));
        let want_jf = matches!(provider_filter, None | Some(MediaProvider::Jellyfin));

        let plex_ok = want_plex && self.plex.is_connected().await;
        let jf_ok = want_jf && self.jellyfin.is_connected().await;

        let (plex_res, jf_res) = tokio::join!(
            async {
                if plex_ok {
                    Some(self.plex.get_albums(None).await)
                } else {
                    None
                }
            },
            async {
                if jf_ok {
                    Some(self.jellyfin.get_albums(None).await)
                } else {
                    None
                }
            }
        );

        let mut albums = Vec::new();
        let mut last_err = None;
        if let Some(r) = plex_res {
            match r {
                Ok(items) => albums.extend(items),
                Err(e) => last_err = Some(e),
            }
        }
        if let Some(r) = jf_res {
            match r {
                Ok(items) => albums.extend(items),
                Err(e) => last_err = Some(e),
            }
        }

        if albums.is_empty() {
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        Ok(albums)
    }

    pub async fn get_album_tracks(&self, album_rating_key: &str) -> AppResult<Vec<Track>> {
        let (prov, raw_id) = parse_provider_key(album_rating_key);
        match prov {
            MediaProvider::Jellyfin => self.jellyfin.get_album_tracks(raw_id).await,
            MediaProvider::Plex => self.plex.get_album_tracks(raw_id).await,
        }
    }

    pub async fn get_artists(
        &self,
        provider_filter: Option<MediaProvider>,
    ) -> AppResult<Vec<Artist>> {
        let want_plex = matches!(provider_filter, None | Some(MediaProvider::Plex));
        let want_jf = matches!(provider_filter, None | Some(MediaProvider::Jellyfin));
        let plex_ok = want_plex && self.plex.is_connected().await;
        let jf_ok = want_jf && self.jellyfin.is_connected().await;

        let (plex_res, jf_res) = tokio::join!(
            async {
                if plex_ok {
                    Some(self.plex.get_artists().await)
                } else {
                    None
                }
            },
            async {
                if jf_ok {
                    Some(self.jellyfin.get_artists().await)
                } else {
                    None
                }
            }
        );

        let mut artists = Vec::new();
        let mut last_err = None;
        for res in [plex_res, jf_res].into_iter().flatten() {
            match res {
                Ok(items) => artists.extend(items),
                Err(e) => last_err = Some(e),
            }
        }
        if artists.is_empty() {
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        artists.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        Ok(artists)
    }

    pub async fn get_playlists(
        &self,
        provider_filter: Option<MediaProvider>,
    ) -> AppResult<Vec<Playlist>> {
        let want_plex = matches!(provider_filter, None | Some(MediaProvider::Plex));
        let want_jf = matches!(provider_filter, None | Some(MediaProvider::Jellyfin));
        let plex_ok = want_plex && self.plex.is_connected().await;
        let jf_ok = want_jf && self.jellyfin.is_connected().await;

        let (plex_res, jf_res) = tokio::join!(
            async {
                if plex_ok {
                    Some(self.plex.get_playlists().await)
                } else {
                    None
                }
            },
            async {
                if jf_ok {
                    Some(self.jellyfin.get_playlists().await)
                } else {
                    None
                }
            }
        );

        let mut playlists = Vec::new();
        let mut last_err = None;
        for res in [plex_res, jf_res].into_iter().flatten() {
            match res {
                Ok(items) => playlists.extend(items),
                Err(e) => last_err = Some(e),
            }
        }
        if playlists.is_empty() {
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        Ok(playlists)
    }

    pub async fn get_playlist_tracks(&self, playlist_rating_key: &str) -> AppResult<Vec<Track>> {
        let (prov, raw_id) = parse_provider_key(playlist_rating_key);
        match prov {
            MediaProvider::Jellyfin => self.jellyfin.get_playlist_tracks(raw_id).await,
            MediaProvider::Plex => self.plex.get_playlist_tracks(raw_id).await,
        }
    }

    pub async fn search(
        &self,
        query: &str,
        provider_filter: Option<MediaProvider>,
    ) -> AppResult<SearchResults> {
        let want_plex = matches!(provider_filter, None | Some(MediaProvider::Plex));
        let want_jf = matches!(provider_filter, None | Some(MediaProvider::Jellyfin));
        let plex_ok = want_plex && self.plex.is_connected().await;
        let jf_ok = want_jf && self.jellyfin.is_connected().await;

        let (plex_res, jf_res) = tokio::join!(
            async {
                if plex_ok {
                    Some(self.plex.search(query).await)
                } else {
                    None
                }
            },
            async {
                if jf_ok {
                    Some(self.jellyfin.search(query).await)
                } else {
                    None
                }
            }
        );

        let mut out = SearchResults::default();
        for res in [plex_res, jf_res].into_iter().flatten() {
            if let Ok(r) = res {
                out.artists.extend(r.artists);
                out.albums.extend(r.albums);
                out.tracks.extend(r.tracks);
                out.playlists.extend(r.playlists);
            }
        }
        Ok(out)
    }
}

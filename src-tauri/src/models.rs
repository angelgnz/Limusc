use std::fmt;

use serde::{Deserialize, Serialize};

// --- Provider ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaProvider {
    #[default]
    Plex,
    Jellyfin,
}

impl MediaProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            MediaProvider::Plex => "plex",
            MediaProvider::Jellyfin => "jellyfin",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "jellyfin" => MediaProvider::Jellyfin,
            _ => MediaProvider::Plex,
        }
    }
}

impl fmt::Display for MediaProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub fn jf_key(raw_id: &str) -> String {
    format!("jf:{raw_id}")
}

pub fn jf_thumb_key(raw_id: &str) -> String {
    format!("jfimg:{raw_id}")
}

pub fn parse_provider_key(key: &str) -> (MediaProvider, &str) {
    if let Some(rest) = key.strip_prefix("jf:") {
        (MediaProvider::Jellyfin, rest)
    } else if let Some(rest) = key.strip_prefix("plex:") {
        (MediaProvider::Plex, rest)
    } else {
        (MediaProvider::Plex, key)
    }
}

pub fn parse_thumb_key(key: &str) -> (MediaProvider, &str) {
    if let Some(rest) = key.strip_prefix("jfimg:") {
        (MediaProvider::Jellyfin, rest)
    } else {
        (MediaProvider::Plex, key)
    }
}

// --- Auth & Plex Servers ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlexPinAuth {
    pub id: u64,
    pub code: String,
    pub auth_url: String,
    pub expires_in: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlexPinPollResult {
    pub authenticated: bool,
    pub username: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlexConnection {
    pub uri: String,
    pub local: bool,
    pub relay: bool,
    pub protocol: String,
    pub address: String,
    pub port: u16,
    pub reachable: bool,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlexServer {
    pub client_identifier: String,
    pub name: String,
    pub owned: bool,
    pub active_uri: Option<String>,
    pub is_local: bool,
    pub is_relay: bool,
    pub connections: Vec<PlexConnection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlexSession {
    pub authenticated: bool,
    pub client_id: String,
    pub username: Option<String>,
    pub active_server: Option<PlexServer>,
    pub music_section_key: Option<String>,
    pub offline_only: bool,
    pub audio_backend: String,
}

// --- Auth & Jellyfin ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyfinPublicInfo {
    pub server_name: String,
    pub id: String,
    pub version: Option<String>,
    pub quick_connect_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyfinQuickConnectInit {
    pub secret: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyfinQuickConnectPoll {
    pub authenticated: bool,
    pub username: Option<String>,
    pub server_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyfinSession {
    pub authenticated: bool,
    pub server_url: Option<String>,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub user_id: Option<String>,
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatusEvent {
    pub connected: bool,
    pub plex_connected: bool,
    pub jellyfin_connected: bool,
    pub server_name: Option<String>,
    pub jellyfin_server_name: Option<String>,
    pub is_local: bool,
    pub is_relay: bool,
    pub offline_only: bool,
    pub message: Option<String>,
}

// --- Library ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicSection {
    pub key: String,
    pub title: String,
    pub section_type: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSpecs {
    pub codec: String,
    pub bitrate_kbps: Option<u32>,
    pub bit_depth: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u32>,
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    #[serde(default)]
    pub provider: MediaProvider,
    pub rating_key: String,
    pub title: String,
    pub thumb_key: Option<String>,
    pub summary: Option<String>,
    pub album_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    #[serde(default)]
    pub provider: MediaProvider,
    pub rating_key: String,
    pub artist_rating_key: Option<String>,
    pub artist_name: String,
    pub title: String,
    pub year: Option<u32>,
    pub thumb_key: Option<String>,
    pub cover_path: Option<String>,
    #[serde(default)]
    pub cover_placeholder: Option<String>,
    pub leaf_count: u32,
    pub downloaded_count: u32,
    pub is_downloaded: bool,
    pub codec_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverAsset {
    pub path: String,
    pub placeholder: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    #[serde(default)]
    pub provider: MediaProvider,
    pub rating_key: String,
    pub key: String,
    pub album_rating_key: Option<String>,
    pub artist_rating_key: Option<String>,
    pub title: String,
    pub artist_name: String,
    pub album_title: String,
    pub track_index: Option<u32>,
    pub disc_index: Option<u32>,
    pub duration_ms: u64,
    pub thumb_key: Option<String>,
    pub part_key: String,
    pub file_size_bytes: Option<u64>,
    pub specs: AudioSpecs,
    pub is_local: bool,
    pub local_path: Option<String>,
    pub cover_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    #[serde(default)]
    pub provider: MediaProvider,
    pub rating_key: String,
    pub title: String,
    pub leaf_count: u32,
    pub duration_ms: u64,
    pub thumb_key: Option<String>,
    pub smart: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub tracks: Vec<Track>,
    pub playlists: Vec<Playlist>,
}

// --- Playback ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackStatus {
    Stopped,
    Playing,
    Paused,
    Buffering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrackSource {
    Local,
    PlexDirectPlay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub track: Track,
    pub source: TrackSource,
    pub prefetched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackStateSnapshot {
    pub status: PlaybackStatus,
    pub current_index: Option<usize>,
    pub current_track: Option<Track>,
    pub current_source: Option<TrackSource>,
    pub queue: Vec<QueueItem>,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f64,
    pub cache_duration_secs: f64,
    pub audio_backend: String,
    pub output_driver: String,
    pub gapless_active: bool,
}

impl Default for PlaybackStateSnapshot {
    fn default() -> Self {
        Self {
            status: PlaybackStatus::Stopped,
            current_index: None,
            current_track: None,
            current_source: None,
            queue: Vec::new(),
            position_ms: 0,
            duration_ms: 0,
            volume: 85.0,
            cache_duration_secs: 0.0,
            audio_backend: if cfg!(feature = "mpv") {
                "libmpv".to_string()
            } else {
                "stub (mpv no compilado)".to_string()
            },
            output_driver: "PipeWire".to_string(),
            gapless_active: cfg!(feature = "mpv"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackProgressEvent {
    pub position_ms: u64,
    pub duration_ms: u64,
    pub cache_duration_secs: f64,
    pub status: PlaybackStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackChangedEvent {
    pub index: Option<usize>,
    pub track: Option<Track>,
    pub source: Option<TrackSource>,
    pub next_track: Option<Track>,
    pub queue: Vec<QueueItem>,
}

// --- Downloads ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedTrackRecord {
    #[serde(default)]
    pub provider: MediaProvider,
    pub rating_key: String,
    pub album_rating_key: Option<String>,
    pub artist_rating_key: Option<String>,
    pub title: String,
    pub artist_name: String,
    pub album_title: String,
    pub track_index: Option<u32>,
    pub disc_index: Option<u32>,
    pub duration_ms: u64,
    pub codec: String,
    pub bitrate_kbps: Option<u32>,
    pub bit_depth: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u32>,
    pub container: Option<String>,
    pub part_key: String,
    pub local_path: String,
    pub file_size_bytes: u64,
    pub cover_path: Option<String>,
    pub downloaded_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub rating_key: String,
    pub album_rating_key: Option<String>,
    pub title: String,
    pub status: DownloadStatus,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub percent: f32,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageStats {
    pub track_count: u64,
    pub album_count: u64,
    pub audio_bytes: u64,
    pub cover_cache_bytes: u64,
    pub total_bytes: u64,
    pub downloads_dir: String,
}

// --- System Theme ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemPalette {
    pub name: String,
    pub source_path: String,
    pub exists: bool,
    pub primary: String,
    pub on_primary: String,
    pub secondary: String,
    pub tertiary: String,
    pub background: String,
    pub surface: String,
    pub surface_container: String,
    pub on_surface: String,
    pub on_surface_variant: String,
    pub outline_variant: String,
}

impl Default for SystemPalette {
    fn default() -> Self {
        Self {
            name: "Limusc Slate".to_string(),
            source_path: String::new(),
            exists: false,
            primary: "#A8B5C4".to_string(),
            on_primary: "#14181E".to_string(),
            secondary: "#86B89C".to_string(),
            tertiary: "#D9A566".to_string(),
            background: "#121417".to_string(),
            surface: "#181B20".to_string(),
            surface_container: "#1E2228".to_string(),
            on_surface: "#E2E5E9".to_string(),
            on_surface_variant: "#A8AFB8".to_string(),
            outline_variant: "#343A44".to_string(),
        }
    }
}

// Mirrors src-tauri/src/models.rs (camelCase via serde)

export type MediaProvider = 'plex' | 'jellyfin';
export type ProviderFilter = 'all' | MediaProvider;

export interface AppErrorPayload {
  code: string;
  message: string;
}

export interface PlexPinAuth {
  id: number;
  code: string;
  authUrl: string;
  expiresIn: number | null;
}

export interface PlexPinPollResult {
  authenticated: boolean;
  username: string | null;
  email: string | null;
}

export interface PlexConnection {
  uri: string;
  local: boolean;
  relay: boolean;
  protocol: string;
  address: string;
  port: number;
  reachable: boolean;
  latencyMs: number | null;
}

export interface PlexServer {
  clientIdentifier: string;
  name: string;
  owned: boolean;
  activeUri: string | null;
  isLocal: boolean;
  isRelay: boolean;
  connections: PlexConnection[];
}

export interface PlexSession {
  authenticated: boolean;
  clientId: string;
  username: string | null;
  activeServer: PlexServer | null;
  musicSectionKey: string | null;
  offlineOnly: boolean;
  audioBackend: string;
}

export interface JellyfinPublicInfo {
  serverName: string;
  id: string;
  version: string | null;
  quickConnectEnabled: boolean;
}

export interface JellyfinQuickConnectInit {
  secret: string;
  code: string;
}

export interface JellyfinQuickConnectPoll {
  authenticated: boolean;
  username: string | null;
  serverName: string | null;
}

export interface JellyfinSession {
  authenticated: boolean;
  serverUrl: string | null;
  serverId: string | null;
  serverName: string | null;
  userId: string | null;
  username: string | null;
}

export interface ConnectionStatusEvent {
  connected: boolean;
  plexConnected: boolean;
  jellyfinConnected: boolean;
  serverName: string | null;
  jellyfinServerName: string | null;
  isLocal: boolean;
  isRelay: boolean;
  offlineOnly: boolean;
  message: string | null;
}

export interface AudioSpecs {
  codec: string;
  bitrateKbps: number | null;
  bitDepth: number | null;
  sampleRateHz: number | null;
  channels: number | null;
  container: string | null;
}

export interface Artist {
  provider: MediaProvider;
  ratingKey: string;
  title: string;
  thumbKey: string | null;
  summary: string | null;
  albumCount: number | null;
}

export interface CoverAsset {
  path: string;
  placeholder: string | null;
}

export interface Album {
  provider: MediaProvider;
  ratingKey: string;
  artistRatingKey: string | null;
  artistName: string;
  title: string;
  year: number | null;
  thumbKey: string | null;
  coverPath: string | null;
  coverPlaceholder?: string | null;
  leafCount: number;
  downloadedCount: number;
  isDownloaded: boolean;
  codecSummary: string | null;
}

export interface Track {
  provider: MediaProvider;
  ratingKey: string;
  key: string;
  albumRatingKey: string | null;
  artistRatingKey: string | null;
  title: string;
  artistName: string;
  albumTitle: string;
  trackIndex: number | null;
  discIndex: number | null;
  durationMs: number;
  thumbKey: string | null;
  partKey: string;
  fileSizeBytes: number | null;
  specs: AudioSpecs;
  isLocal: boolean;
  localPath: string | null;
  coverPath: string | null;
}

export interface Playlist {
  provider: MediaProvider;
  ratingKey: string;
  title: string;
  leafCount: number;
  durationMs: number;
  thumbKey: string | null;
  smart: boolean;
}

export interface SearchResults {
  artists: Artist[];
  albums: Album[];
  tracks: Track[];
  playlists: Playlist[];
}

export type PlaybackStatus = 'stopped' | 'playing' | 'paused' | 'buffering';
export type TrackSource = 'local' | 'plexDirectPlay';

export interface QueueItem {
  track: Track;
  source: TrackSource;
  prefetched: boolean;
}

export interface PlaybackStateSnapshot {
  status: PlaybackStatus;
  currentIndex: number | null;
  currentTrack: Track | null;
  currentSource: TrackSource | null;
  queue: QueueItem[];
  positionMs: number;
  durationMs: number;
  volume: number;
  cacheDurationSecs: number;
  audioBackend: string;
  outputDriver: string;
  gaplessActive: boolean;
}

export interface PlaybackProgressEvent {
  positionMs: number;
  durationMs: number;
  cacheDurationSecs: number;
  status: PlaybackStatus;
}

export interface TrackChangedEvent {
  index: number | null;
  track: Track | null;
  source: TrackSource | null;
  nextTrack: Track | null;
  queue: QueueItem[];
}

export interface DownloadedTrackRecord {
  provider: MediaProvider;
  ratingKey: string;
  albumRatingKey: string | null;
  artistRatingKey: string | null;
  title: string;
  artistName: string;
  albumTitle: string;
  trackIndex: number | null;
  discIndex: number | null;
  durationMs: number;
  codec: string;
  bitrateKbps: number | null;
  bitDepth: number | null;
  sampleRateHz: number | null;
  channels: number | null;
  container: string | null;
  partKey: string;
  localPath: string;
  fileSizeBytes: number;
  coverPath: string | null;
  downloadedAt: number;
}

export type DownloadStatus = 'queued' | 'downloading' | 'completed' | 'failed' | 'cancelled';

export interface DownloadProgressEvent {
  ratingKey: string;
  albumRatingKey: string | null;
  title: string;
  status: DownloadStatus;
  bytesDownloaded: number;
  totalBytes: number;
  percent: number;
  error: string | null;
}

export interface DiskUsageStats {
  trackCount: number;
  albumCount: number;
  audioBytes: number;
  coverCacheBytes: number;
  totalBytes: number;
  downloadsDir: string;
}

export interface SystemPalette {
  name: string;
  sourcePath: string;
  exists: boolean;
  primary: string;
  onPrimary: string;
  secondary: string;
  tertiary: string;
  background: string;
  surface: string;
  surfaceContainer: string;
  onSurface: string;
  onSurfaceVariant: string;
  outlineVariant: string;
}

export type ThemeMode = 'chameleon' | 'custom';
export type ColorScheme = 'dark' | 'light';

export interface CustomThemeColors {
  accent: string;
  secondary: string;
  tertiary: string;
}

export type ViewId = 'now-playing' | 'library' | 'artists' | 'albums' | 'playlists' | 'downloads' | 'settings' | 'album-detail' | 'playlist-detail';

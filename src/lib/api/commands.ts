import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type {
  Album,
  Artist,
  ConnectionStatusEvent,
  CoverAsset,
  DiskUsageStats,
  DownloadedTrackRecord,
  JellyfinPublicInfo,
  JellyfinQuickConnectInit,
  JellyfinQuickConnectPoll,
  JellyfinSession,
  MediaProvider,
  PlaybackStateSnapshot,
  Playlist,
  PlexPinAuth,
  PlexPinPollResult,
  PlexServer,
  PlexSession,
  SearchResults,
  SystemPalette,
  Track,
} from '../types';

export function filePathToAssetUrl(path: string | null | undefined): string | null {
  if (!path) return null;
  if (path.startsWith('asset:') || path.startsWith('http://asset.localhost') || path.startsWith('https://asset.localhost') || path.startsWith('data:')) {
    return path;
  }
  return convertFileSrc(path);
}

// Auth — Plex
export const plexStartPinAuth = () => invoke<PlexPinAuth>('plex_start_pin_auth');
export const plexPollPinAuth = (pinId: number) => invoke<PlexPinPollResult>('plex_poll_pin_auth', { pinId });
export const plexGetSession = () => invoke<PlexSession>('plex_get_session');
export const plexDiscoverServers = () => invoke<PlexServer[]>('plex_discover_servers');
export const plexSelectServer = (serverId: string) => invoke<PlexServer>('plex_select_server', { serverId });
export const plexLogout = () => invoke<void>('plex_logout');

// Auth — Jellyfin
export const jellyfinProbeServer = (serverUrl: string) =>
  invoke<JellyfinPublicInfo>('jellyfin_probe_server', { serverUrl });
export const jellyfinLoginPassword = (serverUrl: string, username: string, password: string) =>
  invoke<JellyfinSession>('jellyfin_login_password', { serverUrl, username, password });
export const jellyfinStartQuickConnect = (serverUrl: string) =>
  invoke<JellyfinQuickConnectInit>('jellyfin_start_quick_connect', { serverUrl });
export const jellyfinPollQuickConnect = (serverUrl: string, secret: string) =>
  invoke<JellyfinQuickConnectPoll>('jellyfin_poll_quick_connect', { serverUrl, secret });
export const jellyfinGetSession = () => invoke<JellyfinSession>('jellyfin_get_session');
export const jellyfinLogout = () => invoke<void>('jellyfin_logout');

// Library
export const getAlbums = (artistRatingKey?: string, provider?: MediaProvider | null) =>
  invoke<Album[]>('get_albums', {
    artistRatingKey: artistRatingKey ?? null,
    provider: provider ?? null,
  });
export const getAlbumTracks = (albumRatingKey: string) =>
  invoke<Track[]>('get_album_tracks', { albumRatingKey });
export const getArtists = (provider?: MediaProvider | null) =>
  invoke<Artist[]>('get_artists', { provider: provider ?? null });
export const getPlaylists = (provider?: MediaProvider | null) =>
  invoke<Playlist[]>('get_playlists', { provider: provider ?? null });
export const getPlaylistTracks = (playlistRatingKey: string) =>
  invoke<Track[]>('get_playlist_tracks', { playlistRatingKey });
export const searchLibrary = (query: string, provider?: MediaProvider | null) =>
  invoke<SearchResults>('search_library', { query, provider: provider ?? null });
export const getCoverPath = (thumbKey: string, size = 240) =>
  invoke<CoverAsset>('get_cover_path', { thumbKey, size });

// Playback
export const playTrack = (track: Track, queue?: Track[], startIndex?: number) =>
  invoke<void>('play_track', { track, queue: queue ?? null, startIndex: startIndex ?? null });
export const playAlbum = (albumRatingKey: string, startIndex = 0, shuffle = false) =>
  invoke<void>('play_album', { albumRatingKey, startIndex, shuffle });
export const playPlaylist = (playlistRatingKey: string, startIndex = 0) =>
  invoke<void>('play_playlist', { playlistRatingKey, startIndex });
export const enqueueTrack = (track: Track, playNext = false) =>
  invoke<void>('enqueue_track', { track, playNext });
export const enqueueTracks = (tracks: Track[], playNext = false, insertAt?: number) =>
  invoke<void>('enqueue_tracks', { tracks, playNext, insertAt: insertAt ?? null });
export const enqueueAlbum = (albumRatingKey: string, playNext = false, insertAt?: number) =>
  invoke<void>('enqueue_album', { albumRatingKey, playNext, insertAt: insertAt ?? null });
export const enqueuePlaylist = (playlistRatingKey: string, playNext = false, insertAt?: number) =>
  invoke<void>('enqueue_playlist', { playlistRatingKey, playNext, insertAt: insertAt ?? null });
export const removeQueueItem = (index: number) =>
  invoke<void>('remove_queue_item', { index });
export const reorderQueueItem = (from: number, to: number) =>
  invoke<void>('reorder_queue_item', { from, to });
export const clearUpcomingQueue = () => invoke<void>('clear_upcoming_queue');
export const togglePause = () => invoke<void>('toggle_pause');
export const play = () => invoke<void>('play');
export const pause = () => invoke<void>('pause');
export const stopPlayback = () => invoke<void>('stop_playback');
export const nextTrack = () => invoke<void>('next_track');
export const prevTrack = () => invoke<void>('prev_track');
export const seekTo = (positionSecs: number) => invoke<void>('seek', { positionSecs });
export const setVolume = (volume: number) => invoke<void>('set_volume', { volume });
export const jumpToQueueIndex = (index: number) => invoke<void>('jump_to_queue_index', { index });
export const getPlaybackState = () => invoke<PlaybackStateSnapshot>('get_playback_state');

// Downloads
export const downloadTrack = (track: Track, album?: Album) =>
  invoke<void>('download_track', { track, album: album ?? null });
export const downloadAlbum = (album: Album) => invoke<number>('download_album', { album });
export const downloadPlaylist = (playlistRatingKey: string) =>
  invoke<number>('download_playlist', { playlistRatingKey });
export const removeDownload = (ratingKey: string, isAlbum = false) =>
  invoke<number>('remove_download', { ratingKey, isAlbum });
export const removePlaylistDownloads = (playlistRatingKey: string) =>
  invoke<number>('remove_playlist_downloads', { playlistRatingKey });
export const listDownloads = () => invoke<DownloadedTrackRecord[]>('list_downloads');
export const listDownloadedAlbums = () => invoke<Album[]>('list_downloaded_albums');
export const getDiskUsage = () => invoke<DiskUsageStats>('get_disk_usage');
export const setOfflineMode = (offline: boolean) => invoke<ConnectionStatusEvent>('set_offline_mode', { offline });
export const getOfflineMode = () => invoke<boolean>('get_offline_mode');

// System theme & window
export const loadSystemPalette = (path?: string) =>
  invoke<SystemPalette>('load_system_palette', { path: path ?? null });
export const setMiniPlayerMode = (enabled: boolean, alwaysOnTop = false) =>
  invoke<void>('set_mini_player_mode', { enabled, alwaysOnTop });
export const getCloseToTray = () => invoke<boolean>('get_close_to_tray');
export const setCloseToTray = (enabled: boolean) => invoke<boolean>('set_close_to_tray', { enabled });

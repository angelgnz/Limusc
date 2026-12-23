import * as api from '../api/commands';
import type {
  Album,
  DiskUsageStats,
  DownloadedTrackRecord,
  DownloadProgressEvent,
  Track,
} from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class DownloadsStore {
  tracks = $state<DownloadedTrackRecord[]>([]);
  albums = $state<Album[]>([]);
  progress = $state<Record<string, DownloadProgressEvent>>({});
  diskUsage = $state<DiskUsageStats>({
    trackCount: 0,
    albumCount: 0,
    audioBytes: 0,
    coverCacheBytes: 0,
    totalBytes: 0,
    downloadsDir: '',
  });
  error = $state<string | null>(null);

  async refresh() {
    try {
      const [tracks, albums, usage] = await Promise.all([
        api.listDownloads(),
        api.listDownloadedAlbums(),
        api.getDiskUsage(),
      ]);
      this.tracks = tracks;
      this.albums = albums;
      this.diskUsage = usage;
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  applyProgress(ev: DownloadProgressEvent) {
    this.progress = { ...this.progress, [ev.ratingKey]: ev };
    if (ev.status === 'completed' || ev.status === 'failed' || ev.status === 'cancelled') {
      void this.refresh();
    }
  }

  trackProgress(ratingKey: string): DownloadProgressEvent | null {
    return this.progress[ratingKey] ?? null;
  }

  isLocalTrack(ratingKey: string): boolean {
    return this.tracks.some((t) => t.ratingKey === ratingKey);
  }

  async downloadTrack(track: Track, album?: Album) {
    this.error = null;
    try {
      await api.downloadTrack(track, album);
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  async downloadAlbum(album: Album) {
    this.error = null;
    try {
      await api.downloadAlbum(album);
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  async downloadPlaylist(playlistRatingKey: string): Promise<number> {
    this.error = null;
    try {
      return await api.downloadPlaylist(playlistRatingKey);
    } catch (e) {
      this.error = extractErrorMessage(e);
      return 0;
    }
  }

  async removePlaylistDownloads(playlistRatingKey: string): Promise<number> {
    this.error = null;
    try {
      const removed = await api.removePlaylistDownloads(playlistRatingKey);
      await this.refresh();
      return removed;
    } catch (e) {
      this.error = extractErrorMessage(e);
      return 0;
    }
  }

  async removeTrack(ratingKey: string) {
    this.error = null;
    try {
      await api.removeDownload(ratingKey, false);
      const next = { ...this.progress };
      delete next[ratingKey];
      this.progress = next;
      await this.refresh();
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  async removeAlbum(ratingKey: string) {
    this.error = null;
    try {
      await api.removeDownload(ratingKey, true);
      await this.refresh();
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }
}

export const downloadsStore = new DownloadsStore();

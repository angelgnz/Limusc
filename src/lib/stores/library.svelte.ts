import { SvelteMap } from 'svelte/reactivity';
import * as api from '../api/commands';
import type { Album, Artist, MediaProvider, Playlist, ProviderFilter, SearchResults, Track } from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class LibraryStore {
  providerFilter = $state<ProviderFilter>('all');
  activeArtistFilter = $state<{ ratingKey: string; title: string } | null>(null);
  albums = $state<Album[]>([]);
  artists = $state<Artist[]>([]);
  playlists = $state<Playlist[]>([]);
  selectedAlbum = $state<Album | null>(null);
  selectedAlbumTracks = $state<Track[]>([]);
  selectedPlaylist = $state<Playlist | null>(null);
  selectedPlaylistTracks = $state<Track[]>([]);
  coverUrls = new SvelteMap<string, string>();
  coverPlaceholders = new SvelteMap<string, string>();
  searchResults = $state<SearchResults>({ artists: [], albums: [], tracks: [], playlists: [] });
  albumsLoading = $state(false);
  artistsLoading = $state(false);
  playlistsLoading = $state(false);
  albumTracksLoading = $state(false);
  playlistTracksLoading = $state(false);
  albumsError = $state<string | null>(null);
  artistsError = $state<string | null>(null);
  playlistsError = $state<string | null>(null);
  albumTracksError = $state<string | null>(null);
  playlistTracksError = $state<string | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);

  private readonly maxCoverConcurrency = 6;
  private readonly maxPendingCovers = 48;
  private readonly failedCoverTtlMs = 60_000;
  private inflightCovers = new Set<string>();
  private pendingCoverQueue: Array<{ cacheKey: string; thumbKey: string; size: number }> = [];
  private pendingCoverSet = new Set<string>();
  private failedCovers = new Map<string, number>();
  private activeLoads = 0;

  private beginLoad() {
    this.activeLoads += 1;
    this.loading = true;
  }

  private endLoad() {
    this.activeLoads = Math.max(0, this.activeLoads - 1);
    this.loading = this.activeLoads > 0;
  }

  private activeProviderParam(): MediaProvider | null {
    return this.providerFilter === 'all' ? null : this.providerFilter;
  }

  async setProviderFilter(next: ProviderFilter) {
    this.providerFilter = next;
    this.activeArtistFilter = null;
    this.failedCovers.clear();
    await Promise.allSettled([
      this.loadAlbums(),
      this.loadArtists(),
      this.loadPlaylists(),
    ]);
  }

  async loadAlbums(artist?: string | { ratingKey: string; title: string }) {
    let artistRatingKey: string | undefined;
    if (typeof artist === 'object' && artist !== null) {
      this.activeArtistFilter = artist;
      artistRatingKey = artist.ratingKey;
    } else if (typeof artist === 'string') {
      artistRatingKey = artist;
    } else {
      this.activeArtistFilter = null;
    }

    this.beginLoad();
    this.albumsLoading = true;
    this.albumsError = null;
    this.failedCovers.clear();
    try {
      const albums = await api.getAlbums(artistRatingKey, this.activeProviderParam());
      for (const a of albums) {
        if (a.thumbKey && a.coverPlaceholder) {
          this.coverPlaceholders.set(a.thumbKey, a.coverPlaceholder);
        }
      }
      this.albums = albums;
      this.error = null;
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.albumsError = msg;
      this.error = msg;
    } finally {
      this.albumsLoading = false;
      this.endLoad();
    }
  }

  async clearArtistFilter() {
    this.activeArtistFilter = null;
    await this.loadAlbums();
  }

  async loadArtists() {
    this.beginLoad();
    this.artistsLoading = true;
    this.artistsError = null;
    try {
      this.artists = await api.getArtists(this.activeProviderParam());
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.artistsError = msg;
      this.error = msg;
    } finally {
      this.artistsLoading = false;
      this.endLoad();
    }
  }

  async loadPlaylists() {
    this.beginLoad();
    this.playlistsLoading = true;
    this.playlistsError = null;
    try {
      this.playlists = await api.getPlaylists(this.activeProviderParam());
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.playlistsError = msg;
      this.error = msg;
    } finally {
      this.playlistsLoading = false;
      this.endLoad();
    }
  }

  async openAlbum(album: Album) {
    this.selectedAlbum = album;
    this.selectedAlbumTracks = [];
    this.beginLoad();
    this.albumTracksLoading = true;
    this.albumTracksError = null;
    try {
      const tracks = await api.getAlbumTracks(album.ratingKey);
      this.selectedAlbumTracks = tracks;
      if (this.selectedAlbum?.ratingKey === album.ratingKey && tracks.length > 0) {
        const downloadedCount = tracks.filter((tr) => tr.isLocal).length;
        this.selectedAlbum = {
          ...this.selectedAlbum,
          artistRatingKey: this.selectedAlbum.artistRatingKey ?? tracks[0]?.artistRatingKey ?? null,
          leafCount: this.selectedAlbum.leafCount > 0 ? this.selectedAlbum.leafCount : tracks.length,
          downloadedCount,
          isDownloaded: downloadedCount > 0 && downloadedCount >= tracks.length,
        };
      }
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.albumTracksError = msg;
      this.error = msg;
    } finally {
      this.albumTracksLoading = false;
      this.endLoad();
    }
  }

  resolveAlbumForTrack(track: Track, extraAlbums: Album[] = []): Album | null {
    const allKnown = [...this.albums, ...extraAlbums];
    if (track.albumRatingKey) {
      const found = allKnown.find((a) => a.ratingKey === track.albumRatingKey);
      if (found) return found;
      return {
        provider: track.provider,
        ratingKey: track.albumRatingKey,
        artistRatingKey: track.artistRatingKey,
        artistName: track.artistName,
        title: track.albumTitle,
        year: null,
        thumbKey: track.thumbKey,
        coverPath: track.coverPath,
        leafCount: 0,
        downloadedCount: track.isLocal ? 1 : 0,
        isDownloaded: track.isLocal,
        codecSummary: null,
      };
    }

    const normTitle = track.albumTitle.trim().toLowerCase();
    const normArtist = track.artistName.trim().toLowerCase();
    return (
      allKnown.find(
        (a) =>
          a.title.trim().toLowerCase() === normTitle &&
          a.artistName.trim().toLowerCase() === normArtist,
      ) ?? null
    );
  }

  async openArtistAlbums(
    artistRatingKey: string | null | undefined,
    artistName: string,
    provider?: MediaProvider,
  ): Promise<boolean> {
    let resolvedKey = artistRatingKey?.trim() || null;
    const normName = artistName.trim().toLowerCase();

    if (!resolvedKey && normName) {
      if (this.artists.length === 0) {
        await this.loadArtists();
      }
      const matchArtist =
        (provider
          ? this.artists.find(
              (a) => a.provider === provider && a.title.trim().toLowerCase() === normName,
            )
          : undefined) ??
        this.artists.find((a) => a.title.trim().toLowerCase() === normName);
      if (matchArtist) {
        resolvedKey = matchArtist.ratingKey;
      }
    }

    if (!resolvedKey && normName) {
      const matchAlbum =
        (provider
          ? this.albums.find(
              (a) =>
                a.provider === provider &&
                a.artistRatingKey &&
                a.artistName.trim().toLowerCase() === normName,
            )
          : undefined) ??
        this.albums.find(
          (a) => a.artistRatingKey && a.artistName.trim().toLowerCase() === normName,
        );
      if (matchAlbum?.artistRatingKey) {
        resolvedKey = matchAlbum.artistRatingKey;
      }
    }

    if (!resolvedKey) return false;
    void this.loadAlbums({ ratingKey: resolvedKey, title: artistName });
    return true;
  }

  async openPlaylist(playlist: Playlist) {
    this.selectedPlaylist = playlist;
    this.selectedPlaylistTracks = [];
    this.beginLoad();
    this.playlistTracksLoading = true;
    this.playlistTracksError = null;
    try {
      this.selectedPlaylistTracks = await api.getPlaylistTracks(playlist.ratingKey);
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.playlistTracksError = msg;
      this.error = msg;
    } finally {
      this.playlistTracksLoading = false;
      this.endLoad();
    }
  }

  async search(query: string) {
    const trimmed = query.trim();
    if (!trimmed) {
      this.searchResults = { artists: [], albums: [], tracks: [], playlists: [] };
      return;
    }
    try {
      this.searchResults = await api.searchLibrary(trimmed, this.activeProviderParam());
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  applyPlaceholders(batch: Record<string, string>) {
    for (const [thumbKey, dataUri] of Object.entries(batch)) {
      if (dataUri) {
        this.coverPlaceholders.set(thumbKey, dataUri);
      }
    }
  }

  getCoverPlaceholder(thumbKey: string | null | undefined): string | null {
    if (!thumbKey) return null;
    return this.coverPlaceholders.get(thumbKey) ?? null;
  }

  private coverCacheKey(thumbKey: string, size: number): string {
    return size <= 256 ? thumbKey : `${thumbKey}@${size}`;
  }

  peekCoverUrl(
    coverPath: string | null | undefined,
    thumbKey: string | null | undefined,
    size = 240,
  ): string | null {
    if (coverPath) {
      return api.filePathToAssetUrl(coverPath);
    }
    if (!thumbKey) return null;
    return this.coverUrls.get(this.coverCacheKey(thumbKey, size)) ?? null;
  }

  getCoverUrl(
    coverPath: string | null | undefined,
    thumbKey: string | null | undefined,
    size = 240,
  ): string | null {
    if (coverPath) {
      return api.filePathToAssetUrl(coverPath);
    }
    if (!thumbKey) return null;
    const cacheKey = this.coverCacheKey(thumbKey, size);
    const cached = this.coverUrls.get(cacheKey);
    if (cached) return cached;
    const failedUntil = this.failedCovers.get(cacheKey);
    if (failedUntil !== undefined) {
      if (Date.now() < failedUntil) return null;
      this.failedCovers.delete(cacheKey);
    }
    if (!this.inflightCovers.has(cacheKey)) {
      this.enqueueCover(cacheKey, thumbKey, size);
    }
    return null;
  }

  private enqueueCover(cacheKey: string, thumbKey: string, size: number) {
    if (this.pendingCoverSet.has(cacheKey)) {
      const idx = this.pendingCoverQueue.findIndex((j) => j.cacheKey === cacheKey);
      if (idx !== -1) this.pendingCoverQueue.splice(idx, 1);
    } else {
      this.pendingCoverSet.add(cacheKey);
    }
    this.pendingCoverQueue.push({ cacheKey, thumbKey, size });
    while (this.pendingCoverQueue.length > this.maxPendingCovers) {
      const evicted = this.pendingCoverQueue.shift();
      if (evicted !== undefined) this.pendingCoverSet.delete(evicted.cacheKey);
    }
    this.pumpCoverQueue();
  }

  private pumpCoverQueue() {
    while (this.inflightCovers.size < this.maxCoverConcurrency && this.pendingCoverQueue.length > 0) {
      const job = this.pendingCoverQueue.pop()!;
      this.pendingCoverSet.delete(job.cacheKey);
      this.inflightCovers.add(job.cacheKey);
      api
        .getCoverPath(job.thumbKey, job.size)
        .then((asset) => {
          const url = api.filePathToAssetUrl(asset.path);
          if (url) {
            this.coverUrls.set(job.cacheKey, url);
          }
          if (asset.placeholder) {
            this.coverPlaceholders.set(job.thumbKey, asset.placeholder);
          }
        })
        .catch(() => {
          this.failedCovers.set(job.cacheKey, Date.now() + this.failedCoverTtlMs);
        })
        .finally(() => {
          this.inflightCovers.delete(job.cacheKey);
          this.pumpCoverQueue();
        });
    }
  }
}

export const libraryStore = new LibraryStore();

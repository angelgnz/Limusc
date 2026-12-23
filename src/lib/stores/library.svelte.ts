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
  private pendingCoverQueue: string[] = [];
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
      this.albums = await api.getAlbums(artistRatingKey, this.activeProviderParam());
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
      this.selectedAlbumTracks = await api.getAlbumTracks(album.ratingKey);
    } catch (e) {
      const msg = extractErrorMessage(e);
      this.albumTracksError = msg;
      this.error = msg;
    } finally {
      this.albumTracksLoading = false;
      this.endLoad();
    }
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

  getCoverUrl(coverPath: string | null | undefined, thumbKey: string | null | undefined): string | null {
    if (coverPath) {
      return api.filePathToAssetUrl(coverPath);
    }
    if (!thumbKey) return null;
    const cached = this.coverUrls.get(thumbKey);
    if (cached) return cached;
    const failedUntil = this.failedCovers.get(thumbKey);
    if (failedUntil !== undefined) {
      if (Date.now() < failedUntil) return null;
      this.failedCovers.delete(thumbKey);
    }
    if (!this.inflightCovers.has(thumbKey)) {
      this.enqueueCover(thumbKey);
    }
    return null;
  }

  private enqueueCover(thumbKey: string) {
    if (this.pendingCoverSet.has(thumbKey)) {
      const idx = this.pendingCoverQueue.indexOf(thumbKey);
      if (idx !== -1) this.pendingCoverQueue.splice(idx, 1);
    } else {
      this.pendingCoverSet.add(thumbKey);
    }
    this.pendingCoverQueue.push(thumbKey);
    while (this.pendingCoverQueue.length > this.maxPendingCovers) {
      const evicted = this.pendingCoverQueue.shift();
      if (evicted !== undefined) this.pendingCoverSet.delete(evicted);
    }
    this.pumpCoverQueue();
  }

  private pumpCoverQueue() {
    while (this.inflightCovers.size < this.maxCoverConcurrency && this.pendingCoverQueue.length > 0) {
      const thumbKey = this.pendingCoverQueue.pop()!;
      this.pendingCoverSet.delete(thumbKey);
      this.inflightCovers.add(thumbKey);
      api
        .getCoverPath(thumbKey, 400)
        .then((localPath) => {
          const url = api.filePathToAssetUrl(localPath);
          if (url) {
            this.coverUrls.set(thumbKey, url);
          }
        })
        .catch(() => {
          this.failedCovers.set(thumbKey, Date.now() + this.failedCoverTtlMs);
        })
        .finally(() => {
          this.inflightCovers.delete(thumbKey);
          this.pumpCoverQueue();
        });
    }
  }
}

export const libraryStore = new LibraryStore();

import * as api from '../api/commands';
import type { Album, Artist, MediaProvider, Playlist, ProviderFilter, SearchResults, Track } from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class LibraryStore {
  providerFilter = $state<ProviderFilter>('all');
  albums = $state<Album[]>([]);
  artists = $state<Artist[]>([]);
  playlists = $state<Playlist[]>([]);
  selectedAlbum = $state<Album | null>(null);
  selectedAlbumTracks = $state<Track[]>([]);
  selectedPlaylist = $state<Playlist | null>(null);
  selectedPlaylistTracks = $state<Track[]>([]);
  coverUrls = $state<Record<string, string>>({});
  searchResults = $state<SearchResults>({ artists: [], albums: [], tracks: [], playlists: [] });
  loading = $state(false);
  error = $state<string | null>(null);

  private inflightCovers = new Set<string>();

  private activeProviderParam(): MediaProvider | null {
    return this.providerFilter === 'all' ? null : this.providerFilter;
  }

  async setProviderFilter(next: ProviderFilter) {
    this.providerFilter = next;
    await Promise.allSettled([
      this.loadAlbums(),
      this.loadArtists(),
      this.loadPlaylists(),
    ]);
  }

  async loadAlbums(artistRatingKey?: string) {
    this.loading = true;
    this.error = null;
    try {
      this.albums = await api.getAlbums(artistRatingKey, this.activeProviderParam());
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async loadArtists() {
    this.loading = true;
    this.error = null;
    try {
      this.artists = await api.getArtists(this.activeProviderParam());
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async loadPlaylists() {
    this.loading = true;
    this.error = null;
    try {
      this.playlists = await api.getPlaylists(this.activeProviderParam());
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async openAlbum(album: Album) {
    this.selectedAlbum = album;
    this.selectedAlbumTracks = [];
    this.loading = true;
    this.error = null;
    try {
      this.selectedAlbumTracks = await api.getAlbumTracks(album.ratingKey);
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async openPlaylist(playlist: Playlist) {
    this.selectedPlaylist = playlist;
    this.selectedPlaylistTracks = [];
    this.loading = true;
    this.error = null;
    try {
      this.selectedPlaylistTracks = await api.getPlaylistTracks(playlist.ratingKey);
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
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
    if (thumbKey && this.coverUrls[thumbKey]) {
      return this.coverUrls[thumbKey];
    }
    if (thumbKey && !this.inflightCovers.has(thumbKey)) {
      this.inflightCovers.add(thumbKey);
      api
        .getCoverPath(thumbKey, 400)
        .then((localPath) => {
          const url = api.filePathToAssetUrl(localPath);
          if (url) {
            this.coverUrls = { ...this.coverUrls, [thumbKey]: url };
          }
        })
        .catch(() => {
          // ignore uncached covers in offline mode
        })
        .finally(() => {
          this.inflightCovers.delete(thumbKey);
        });
    }
    return null;
  }
}

export const libraryStore = new LibraryStore();

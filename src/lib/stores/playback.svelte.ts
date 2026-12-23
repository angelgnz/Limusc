import * as api from '../api/commands';
import type {
  PlaybackProgressEvent,
  PlaybackStateSnapshot,
  Track,
  TrackChangedEvent,
} from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class PlaybackStore {
  snapshot = $state<PlaybackStateSnapshot>({
    status: 'stopped',
    currentIndex: null,
    currentTrack: null,
    currentSource: null,
    queue: [],
    positionMs: 0,
    durationMs: 0,
    volume: 85,
    cacheDurationSecs: 0,
    audioBackend: 'libmpv',
    outputDriver: 'PipeWire',
    gaplessActive: true,
  });

  lastError = $state<string | null>(null);

  get currentTrack(): Track | null {
    return this.snapshot.currentTrack;
  }

  get nextTrack(): Track | null {
    const idx = this.snapshot.currentIndex;
    if (idx === null) return null;
    return this.snapshot.queue[idx + 1]?.track ?? null;
  }

  get upNext(): typeof this.snapshot.queue {
    const idx = this.snapshot.currentIndex;
    if (idx === null) return this.snapshot.queue;
    return this.snapshot.queue.slice(idx + 1);
  }

  get progressPercent(): number {
    if (!this.snapshot.durationMs || this.snapshot.durationMs <= 0) return 0;
    return Math.min(100, Math.max(0, (this.snapshot.positionMs / this.snapshot.durationMs) * 100));
  }

  async sync() {
    try {
      this.snapshot = await api.getPlaybackState();
    } catch {
      // ignore during startup
    }
  }

  applyState(snap: PlaybackStateSnapshot) {
    this.snapshot = snap;
  }

  applyProgress(ev: PlaybackProgressEvent) {
    this.snapshot = {
      ...this.snapshot,
      positionMs: ev.positionMs,
      durationMs: ev.durationMs > 0 ? ev.durationMs : this.snapshot.durationMs,
      cacheDurationSecs: ev.cacheDurationSecs,
      status: ev.status,
    };
  }

  applyTrackChanged(ev: TrackChangedEvent) {
    this.snapshot = {
      ...this.snapshot,
      currentIndex: ev.index,
      currentTrack: ev.track,
      currentSource: ev.source,
      queue: ev.queue,
      positionMs: 0,
      durationMs: ev.track?.durationMs ?? 0,
    };
  }

  setError(msg: string | null) {
    this.lastError = msg;
  }

  async playTrack(track: Track, queue?: Track[], startIndex?: number) {
    this.lastError = null;
    try {
      await api.playTrack(track, queue, startIndex);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async playAlbum(albumRatingKey: string, startIndex = 0, shuffle = false) {
    this.lastError = null;
    try {
      await api.playAlbum(albumRatingKey, startIndex, shuffle);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async playPlaylist(playlistRatingKey: string, startIndex = 0) {
    this.lastError = null;
    try {
      await api.playPlaylist(playlistRatingKey, startIndex);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async enqueue(track: Track, playNext = false) {
    try {
      await api.enqueueTrack(track, playNext);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async enqueueTracks(tracks: Track[], playNext = false, insertAt?: number) {
    try {
      await api.enqueueTracks(tracks, playNext, insertAt);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async enqueueAlbum(albumRatingKey: string, playNext = false, insertAt?: number) {
    try {
      await api.enqueueAlbum(albumRatingKey, playNext, insertAt);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async enqueuePlaylist(playlistRatingKey: string, playNext = false, insertAt?: number) {
    try {
      await api.enqueuePlaylist(playlistRatingKey, playNext, insertAt);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async removeQueueItem(index: number) {
    try {
      await api.removeQueueItem(index);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async reorderQueueItem(from: number, to: number) {
    try {
      await api.reorderQueueItem(from, to);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async clearUpcoming() {
    try {
      await api.clearUpcomingQueue();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async togglePause() {
    try {
      await api.togglePause();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async play() {
    try {
      await api.play();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async pause() {
    try {
      await api.pause();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async stop() {
    try {
      await api.stopPlayback();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async next() {
    try {
      await api.nextTrack();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async prev() {
    try {
      await api.prevTrack();
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async seekPercent(percent: number) {
    const durSecs = (this.snapshot.durationMs || 0) / 1000;
    if (durSecs <= 0) return;
    const target = Math.max(0, Math.min(durSecs, (percent / 100) * durSecs));
    try {
      await api.seekTo(target);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async setVolume(volume: number) {
    const clamped = Math.max(0, Math.min(100, volume));
    this.snapshot = { ...this.snapshot, volume: clamped };
    try {
      await api.setVolume(clamped);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }

  async jumpTo(index: number) {
    try {
      await api.jumpToQueueIndex(index);
    } catch (e) {
      this.lastError = extractErrorMessage(e);
    }
  }
}

export const playbackStore = new PlaybackStore();

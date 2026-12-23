import type { Album, Playlist, Track } from '../types';
import { playbackStore } from './playback.svelte';
import { uiStore } from './ui.svelte';
import { t } from '../i18n/index.svelte';

export type DragPayload =
  | { kind: 'album'; album: Album }
  | { kind: 'track'; track: Track; album?: Album }
  | { kind: 'playlist'; playlist: Playlist }
  | { kind: 'queue-item'; absIndex: number; track: Track };

const DRAG_THRESHOLD_PX = 6;

class DragStore {
  payload = $state<DragPayload | null>(null);
  active = $state(false);
  pointerX = $state(0);
  pointerY = $state(0);
  overQueue = $state(false);
  dropAbsIndex = $state<number | null>(null);

  private pendingPayload: DragPayload | null = null;
  private startX = 0;
  private startY = 0;
  private pointerId: number | null = null;
  private recentDragUntil = 0;
  private boundMove: ((e: PointerEvent) => void) | null = null;
  private boundUp: ((e: PointerEvent) => void) | null = null;
  private boundKey: ((e: KeyboardEvent) => void) | null = null;
  private boundSelectStart: ((e: Event) => void) | null = null;

  get label(): string {
    const p = this.payload;
    if (!p) return '';
    if (p.kind === 'album') return p.album.title;
    if (p.kind === 'playlist') return p.playlist.title;
    return p.track.title;
  }

  get kindTag(): string {
    const p = this.payload;
    if (!p) return '';
    if (p.kind === 'album') return t('drag.album');
    if (p.kind === 'playlist') return t('drag.playlist');
    if (p.kind === 'queue-item') return t('drag.reorder');
    return t('drag.track');
  }

  consumeRecentDrag(): boolean {
    if (Date.now() < this.recentDragUntil) {
      this.recentDragUntil = 0;
      return true;
    }
    return false;
  }

  beginPotentialDrag(e: PointerEvent, payload: DragPayload, immediate = false) {
    if (e.button !== 0) return;
    // Do not hijack clicks on explicit inner action buttons (like download badge)
    if (!immediate && (e.target as HTMLElement | null)?.closest('[data-no-drag]')) {
      return;
    }

    this.cancel();
    window.getSelection()?.removeAllRanges();
    this.pendingPayload = payload;
    this.startX = e.clientX;
    this.startY = e.clientY;
    this.pointerX = e.clientX;
    this.pointerY = e.clientY;
    this.pointerId = e.pointerId;

    if (immediate) {
      this.activate();
    }

    this.boundMove = (ev: PointerEvent) => this.handleMove(ev);
    this.boundUp = (ev: PointerEvent) => this.handleUp(ev);
    this.boundKey = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') {
        ev.preventDefault();
        this.cancel();
      }
    };
    this.boundSelectStart = (ev: Event) => {
      ev.preventDefault();
    };

    window.addEventListener('pointermove', this.boundMove, { passive: true });
    window.addEventListener('pointerup', this.boundUp);
    window.addEventListener('pointercancel', this.boundUp);
    window.addEventListener('keydown', this.boundKey);
    window.addEventListener('selectstart', this.boundSelectStart);
  }

  private activate() {
    if (!this.pendingPayload) return;
    window.getSelection()?.removeAllRanges();
    this.payload = this.pendingPayload;
    this.active = true;
    uiStore.closeActionMenu();
    if (!uiStore.queueOpen && !uiStore.isCompact) {
      uiStore.queueOpen = true;
    }
    document.documentElement.classList.add('limusc-dragging');
  }

  private handleMove(e: PointerEvent) {
    if (this.pointerId !== null && e.pointerId !== this.pointerId) return;
    this.pointerX = e.clientX;
    this.pointerY = e.clientY;

    if (!this.active) {
      const dist = Math.hypot(e.clientX - this.startX, e.clientY - this.startY);
      if (dist >= DRAG_THRESHOLD_PX) {
        this.activate();
      } else {
        return;
      }
    }

    this.updateQueueHitTest(e.clientX, e.clientY);
  }

  private updateQueueHitTest(x: number, y: number) {
    const zone = document.querySelector('[data-queue-dropzone]') as HTMLElement | null;
    if (!zone) {
      this.overQueue = false;
      this.dropAbsIndex = null;
      return;
    }
    const zr = zone.getBoundingClientRect();
    const inside = x >= zr.left && x <= zr.right && y >= zr.top && y <= zr.bottom;
    this.overQueue = inside;

    if (!inside) {
      this.dropAbsIndex = null;
      return;
    }

    const rows = Array.from(zone.querySelectorAll<HTMLElement>('[data-queue-abs-index]'));
    if (rows.length === 0) {
      const base = (playbackStore.snapshot.currentIndex ?? -1) + 1;
      this.dropAbsIndex = base;
      return;
    }

    for (const row of rows) {
      const r = row.getBoundingClientRect();
      const midY = r.top + r.height / 2;
      if (y < midY) {
        const idx = Number(row.dataset.queueAbsIndex);
        this.dropAbsIndex = Number.isFinite(idx) ? idx : null;
        return;
      }
    }

    // Past the last row -> insert at the very end of the queue
    this.dropAbsIndex = playbackStore.snapshot.queue.length;
  }

  private async handleUp(e: PointerEvent) {
    if (this.pointerId !== null && e.pointerId !== this.pointerId) return;

    const wasActive = this.active;
    const payload = this.payload;
    const overQueue = this.overQueue;
    const dropIdx = this.dropAbsIndex;

    this.cleanupListeners();
    this.resetState();

    if (!wasActive || !payload) return;
    this.recentDragUntil = Date.now() + 250;

    if (!overQueue) return;

    const insertAt = dropIdx ?? undefined;

    if (payload.kind === 'queue-item') {
      if (dropIdx !== null) {
        await playbackStore.reorderQueueItem(payload.absIndex, dropIdx);
      }
    } else if (payload.kind === 'track') {
      await playbackStore.enqueueTracks([payload.track], false, insertAt);
      uiStore.showToast(t('drag.trackAdded', { title: payload.track.title }));
    } else if (payload.kind === 'album') {
      await playbackStore.enqueueAlbum(payload.album.ratingKey, false, insertAt);
      uiStore.showToast(t('drag.albumAdded', { title: payload.album.title }));
    } else if (payload.kind === 'playlist') {
      await playbackStore.enqueuePlaylist(payload.playlist.ratingKey, false, insertAt);
      uiStore.showToast(t('drag.playlistAdded', { title: payload.playlist.title }));
    }
  }

  cancel() {
    this.cleanupListeners();
    this.resetState();
  }

  private cleanupListeners() {
    if (this.boundMove) window.removeEventListener('pointermove', this.boundMove);
    if (this.boundUp) {
      window.removeEventListener('pointerup', this.boundUp);
      window.removeEventListener('pointercancel', this.boundUp);
    }
    if (this.boundKey) window.removeEventListener('keydown', this.boundKey);
    if (this.boundSelectStart) window.removeEventListener('selectstart', this.boundSelectStart);
    this.boundMove = null;
    this.boundUp = null;
    this.boundKey = null;
    this.boundSelectStart = null;
  }

  private resetState() {
    this.payload = null;
    this.pendingPayload = null;
    this.active = false;
    this.overQueue = false;
    this.dropAbsIndex = null;
    this.pointerId = null;
    document.documentElement.classList.remove('limusc-dragging');
  }
}

export const dragStore = new DragStore();

import * as api from '../api/commands';
import type { Album, Playlist, Track, ViewId } from '../types';

export type ActionMenuTarget =
  | { kind: 'album'; album: Album; x: number; y: number }
  | { kind: 'track'; track: Track; album?: Album; queue?: Track[]; startIndex?: number; x: number; y: number }
  | { kind: 'playlist'; playlist: Playlist; x: number; y: number };

class UiStore {
  view = $state<ViewId>('library');
  lastListView = $state<'library' | 'albums' | 'downloads'>('library');
  cursorIndex = $state(0);
  queueOpen = $state(true);
  commandPaletteOpen = $state(false);
  actionMenu = $state<ActionMenuTarget | null>(null);
  miniPlayer = $state(false);
  autoCollapsedMini = $state(false);
  alwaysOnTop = $state(false);
  toast = $state<string | null>(null);

  private toastTimer: ReturnType<typeof setTimeout> | null = null;

  get isCompact(): boolean {
    return this.miniPlayer || this.autoCollapsedMini;
  }

  navigate(next: ViewId) {
    if (next === 'library' || next === 'albums' || next === 'downloads') {
      this.lastListView = next;
    }
    this.view = next;
    this.cursorIndex = 0;
    this.actionMenu = null;
  }

  openActionMenu(target: ActionMenuTarget) {
    this.actionMenu = target;
  }

  closeActionMenu() {
    this.actionMenu = null;
  }

  openPalette() {
    this.commandPaletteOpen = true;
  }

  closePalette() {
    this.commandPaletteOpen = false;
  }

  showToast(message: string, durationMs = 2800) {
    this.toast = message;
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toast = null;
    }, durationMs);
  }

  async toggleMiniPlayer() {
    const next = !this.miniPlayer;
    this.miniPlayer = next;
    try {
      await api.setMiniPlayerMode(next, next ? this.alwaysOnTop : false);
    } catch {
      // Ignore if running in plain browser preview
    }
  }

  async toggleAlwaysOnTop() {
    this.alwaysOnTop = !this.alwaysOnTop;
    if (this.miniPlayer) {
      try {
        await api.setMiniPlayerMode(true, this.alwaysOnTop);
      } catch {
        // ignore
      }
    }
  }
}

export const uiStore = new UiStore();

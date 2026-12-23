import * as api from '../api/commands';
import type { ViewId } from '../types';

class UiStore {
  view = $state<ViewId>('library');
  cursorIndex = $state(0);
  queueOpen = $state(true);
  commandPaletteOpen = $state(false);
  miniPlayer = $state(false);
  autoCollapsedMini = $state(false);
  alwaysOnTop = $state(false);
  toast = $state<string | null>(null);

  private toastTimer: ReturnType<typeof setTimeout> | null = null;

  get isCompact(): boolean {
    return this.miniPlayer || this.autoCollapsedMini;
  }

  navigate(next: ViewId) {
    this.view = next;
    this.cursorIndex = 0;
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

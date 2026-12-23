import * as api from '../api/commands';
import type { Album, Playlist, Track, ViewId } from '../types';

export type ActionMenuTarget =
  | { kind: 'album'; album: Album; x: number; y: number }
  | { kind: 'track'; track: Track; album?: Album; queue?: Track[]; startIndex?: number; x: number; y: number }
  | { kind: 'playlist'; playlist: Playlist; x: number; y: number };

export type NowPlayingStyle = 'cover' | 'disc' | 'cassette';

const NOW_PLAYING_STYLE_KEY = 'limusc:now-playing-style';

function loadNowPlayingStyle(): NowPlayingStyle {
  try {
    const raw = localStorage.getItem(NOW_PLAYING_STYLE_KEY);
    if (raw === 'disc' || raw === 'cover' || raw === 'cassette') return raw;
  } catch {
    // ignore storage errors
  }
  return 'cover';
}

class UiStore {
  view = $state<ViewId>('library');
  lastListView = $state<'library' | 'albums' | 'downloads'>('library');
  cursorIndex = $state(0);
  cursorKeyboardSeq = $state(0);
  queueOpen = $state(true);
  commandPaletteOpen = $state(false);
  shortcutsOpen = $state(false);
  actionMenu = $state<ActionMenuTarget | null>(null);
  miniPlayer = $state(false);
  autoCollapsedMini = $state(false);
  alwaysOnTop = $state(false);
  toast = $state<string | null>(null);
  closeToTray = $state(true);
  nowPlayingStyle = $state<NowPlayingStyle>(loadNowPlayingStyle());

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

  setCursorFromKeyboard(index: number) {
    this.cursorIndex = index;
    this.cursorKeyboardSeq += 1;
  }

  openActionMenu(target: ActionMenuTarget) {
    this.actionMenu = target;
  }

  closeActionMenu() {
    this.actionMenu = null;
  }

  openPalette() {
    this.shortcutsOpen = false;
    this.commandPaletteOpen = true;
  }

  closePalette() {
    this.commandPaletteOpen = false;
  }

  openShortcuts() {
    this.actionMenu = null;
    this.commandPaletteOpen = false;
    this.shortcutsOpen = true;
  }

  closeShortcuts() {
    this.shortcutsOpen = false;
  }

  toggleShortcuts() {
    if (this.shortcutsOpen) this.closeShortcuts();
    else this.openShortcuts();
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

  setNowPlayingStyle(style: NowPlayingStyle) {
    this.nowPlayingStyle = style;
    try {
      localStorage.setItem(NOW_PLAYING_STYLE_KEY, style);
    } catch {
      // ignore storage errors
    }
  }

  async loadCloseToTray() {
    try {
      this.closeToTray = await api.getCloseToTray();
    } catch {
      // Ignore if running in plain browser preview
    }
  }

  async setCloseToTray(enabled: boolean) {
    const previous = this.closeToTray;
    this.closeToTray = enabled;
    try {
      this.closeToTray = await api.setCloseToTray(enabled);
    } catch {
      this.closeToTray = previous;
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

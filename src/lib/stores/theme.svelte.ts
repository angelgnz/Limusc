import type { ColorScheme, CustomThemeColors, ThemeMode } from '../types';
import { extractPaletteFromImageUrl, pickOnColorHex } from '../utils/colorExtract';

const STORAGE_KEY = 'limusc:theme';

interface PersistedTheme {
  mode: ThemeMode;
  scheme: ColorScheme;
  customColors: CustomThemeColors;
}

const DEFAULT_CUSTOM_COLORS: CustomThemeColors = {
  accent: '#E5A855',
  secondary: '#5DA886',
  tertiary: '#6898C4',
};

function loadPersisted(): Partial<PersistedTheme> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY) ?? localStorage.getItem('tono:theme');
    if (!raw) return {};
    return (JSON.parse(raw) as Partial<PersistedTheme>) ?? {};
  } catch {
    return {};
  }
}

class ThemeStore {
  mode = $state<ThemeMode>('chameleon');
  scheme = $state<ColorScheme>('dark');
  tone1 = $state('#E5A855');
  tone2 = $state('#6898C4');
  tone3 = $state('#3D495C');
  accent = $state('#E5A855');
  accentOn = $state('#14181E');
  customColors = $state<CustomThemeColors>({ ...DEFAULT_CUSTOM_COLORS });

  private lastCoverUrl: string | null = null;

  constructor() {
    const saved = loadPersisted();
    if (saved.mode === 'chameleon' || saved.mode === 'custom') {
      this.mode = saved.mode;
    }
    if (saved.scheme === 'dark' || saved.scheme === 'light') {
      this.scheme = saved.scheme;
    }
    if (saved.customColors?.accent && saved.customColors?.secondary && saved.customColors?.tertiary) {
      this.customColors = { ...saved.customColors };
    }
  }

  get modeLabel(): string {
    return this.mode === 'custom' ? 'Custom' : 'Camaleón';
  }

  private persist() {
    try {
      const data: PersistedTheme = {
        mode: this.mode,
        scheme: this.scheme,
        customColors: this.customColors,
      };
      localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
    } catch {
      // ignore storage errors
    }
  }

  applyToRoot() {
    const docEl = document.documentElement;
    const root = docEl.style;
    docEl.dataset.scheme = this.scheme;
    root.colorScheme = this.scheme;

    if (this.mode === 'custom') {
      const c = this.customColors;
      root.setProperty('--accent', c.accent);
      root.setProperty('--accent-on', pickOnColorHex(c.accent));
      root.setProperty('--secondary', c.secondary);
      root.setProperty('--tertiary', c.tertiary);
      root.setProperty('--tone-1', c.accent);
      root.setProperty('--tone-2', c.secondary);
      root.setProperty('--tone-3', c.tertiary);
    } else {
      root.removeProperty('--secondary');
      root.removeProperty('--tertiary');
      root.setProperty('--accent', this.accent);
      root.setProperty('--accent-on', this.accentOn);
      root.setProperty('--tone-1', this.tone1);
      root.setProperty('--tone-2', this.tone2);
      root.setProperty('--tone-3', this.tone3);
    }
  }

  async setScheme(next: ColorScheme) {
    this.scheme = next;
    this.persist();
    this.applyToRoot();
    if (this.mode === 'chameleon' && this.lastCoverUrl) {
      await this.morphFromCover(this.lastCoverUrl);
    }
  }

  async setMode(next: ThemeMode) {
    this.mode = next;
    this.persist();
    if (next === 'chameleon' && this.lastCoverUrl) {
      await this.morphFromCover(this.lastCoverUrl);
    } else {
      this.applyToRoot();
    }
  }

  setCustomColor(key: keyof CustomThemeColors, hex: string) {
    this.customColors = { ...this.customColors, [key]: hex };
    this.persist();
    if (this.mode === 'custom') {
      this.applyToRoot();
    }
  }

  applyCustomPreset(colors: CustomThemeColors) {
    this.customColors = { ...colors };
    this.mode = 'custom';
    this.persist();
    this.applyToRoot();
  }

  async morphFromCover(url: string | null) {
    if (!url) return;
    this.lastCoverUrl = url;
    const pal = await extractPaletteFromImageUrl(url, this.scheme);
    this.tone1 = pal.tone1;
    this.tone2 = pal.tone2;
    this.tone3 = pal.tone3;
    this.accent = pal.accent;
    this.accentOn = pal.accentOn;
    if (this.mode === 'chameleon') {
      this.applyToRoot();
    }
  }
}

export const themeStore = new ThemeStore();

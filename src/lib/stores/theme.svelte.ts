import * as api from '../api/commands';
import type { SystemPalette, ThemeMode } from '../types';
import { extractPaletteFromImageUrl } from '../utils/colorExtract';

class ThemeStore {
  mode = $state<ThemeMode>('cover');
  tone1 = $state('#D9A566');
  tone2 = $state('#6C7A89');
  tone3 = $state('#313742');
  accent = $state('#D9A566');
  accentOn = $state('#1E1608');
  systemPalette = $state<SystemPalette | null>(null);
  palettePath = $state('~/.config/tono/palette.json');
  statusNote = $state<string | null>(null);

  applyToRoot() {
    const root = document.documentElement.style;
    if (this.mode === 'system' && this.systemPalette) {
      const p = this.systemPalette;
      root.setProperty('--bg', p.background);
      root.setProperty('--surface-low', p.surface);
      root.setProperty('--surface', p.surfaceContainer);
      root.setProperty('--on-surface', p.onSurface);
      root.setProperty('--on-surface-muted', p.onSurfaceVariant);
      root.setProperty('--outline-variant', p.outlineVariant);
      root.setProperty('--primary', p.primary);
      root.setProperty('--accent', p.primary);
      root.setProperty('--accent-on', p.onPrimary);
      root.setProperty('--secondary', p.secondary);
      root.setProperty('--tertiary', p.tertiary);
      root.setProperty('--tone-1', p.primary);
      root.setProperty('--tone-2', p.secondary);
      root.setProperty('--tone-3', p.tertiary);
    } else {
      root.setProperty('--bg', '#121417');
      root.setProperty('--surface-low', '#181B20');
      root.setProperty('--surface', '#1E2228');
      root.setProperty('--on-surface', '#E2E5E9');
      root.setProperty('--on-surface-muted', '#A8AFB8');
      root.setProperty('--outline-variant', '#343A44');
      root.setProperty('--primary', '#A8B5C4');
      root.setProperty('--secondary', '#86B89C');
      root.setProperty('--tertiary', '#D9A566');
      root.setProperty('--accent', this.accent);
      root.setProperty('--accent-on', this.accentOn);
      root.setProperty('--tone-1', this.tone1);
      root.setProperty('--tone-2', this.tone2);
      root.setProperty('--tone-3', this.tone3);
    }
  }

  async setMode(next: ThemeMode) {
    this.mode = next;
    if (next === 'system') {
      await this.reloadSystemPalette();
    } else {
      this.applyToRoot();
    }
  }

  async reloadSystemPalette(customPath?: string) {
    const target = customPath ?? this.palettePath;
    if (customPath !== undefined) {
      this.palettePath = customPath;
    }
    try {
      const pal = await api.loadSystemPalette(target);
      this.systemPalette = pal;
      this.statusNote = pal.exists
        ? `Paleta "${pal.name}" cargada`
        : `Archivo no encontrado; usando Tono Slate`;
      if (this.mode === 'system') {
        this.applyToRoot();
      }
    } catch {
      this.statusNote = 'No se pudo leer la paleta externa';
    }
  }

  async morphFromCover(url: string | null) {
    if (!url) return;
    const pal = await extractPaletteFromImageUrl(url);
    this.tone1 = pal.tone1;
    this.tone2 = pal.tone2;
    this.tone3 = pal.tone3;
    this.accent = pal.accent;
    this.accentOn = pal.accentOn;
    if (this.mode === 'cover') {
      this.applyToRoot();
    }
  }
}

export const themeStore = new ThemeStore();

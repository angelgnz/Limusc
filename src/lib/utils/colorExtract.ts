import type { ColorScheme } from '../types';

export interface ExtractedPalette {
  tone1: string;
  tone2: string;
  tone3: string;
  accent: string;
  accentOn: string;
}

const DEFAULT_PALETTE: ExtractedPalette = {
  tone1: '#E5A855',
  tone2: '#6898C4',
  tone3: '#3D495C',
  accent: '#E5A855',
  accentOn: '#14181E',
};

function toHex(r: number, g: number, b: number): string {
  const clamp = (n: number) => Math.max(0, Math.min(255, Math.round(n)));
  return (
    '#' +
    [clamp(r), clamp(g), clamp(b)]
      .map((n) => n.toString(16).padStart(2, '0'))
      .join('')
  );
}

function relativeLuminance(r: number, g: number, b: number): number {
  const toLinear = (c: number) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  const rn = r / 255;
  const gn = g / 255;
  const bn = b / 255;
  const max = Math.max(rn, gn, bn);
  const min = Math.min(rn, gn, bn);
  const l = (max + min) / 2;
  if (max === min) return [0, 0, l];
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  let h = 0;
  if (max === rn) {
    h = ((gn - bn) / d + (gn < bn ? 6 : 0)) / 6;
  } else if (max === gn) {
    h = ((bn - rn) / d + 2) / 6;
  } else {
    h = ((rn - gn) / d + 4) / 6;
  }
  return [h, s, l];
}

function hslToRgb(h: number, s: number, l: number): [number, number, number] {
  if (s === 0) {
    const v = l * 255;
    return [v, v, v];
  }
  const hue2rgb = (p: number, q: number, t: number) => {
    let tt = t;
    if (tt < 0) tt += 1;
    if (tt > 1) tt -= 1;
    if (tt < 1 / 6) return p + (q - p) * 6 * tt;
    if (tt < 1 / 2) return q;
    if (tt < 2 / 3) return p + (q - p) * (2 / 3 - tt) * 6;
    return p;
  };
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
  const p = 2 * l - q;
  return [
    hue2rgb(p, q, h + 1 / 3) * 255,
    hue2rgb(p, q, h) * 255,
    hue2rgb(p, q, h - 1 / 3) * 255,
  ];
}

function boostSaturation(
  r: number,
  g: number,
  b: number,
  mult: number,
  minSat: number,
  maxSat: number,
): [number, number, number] {
  const [h, s, l] = rgbToHsl(r, g, b);
  // Preserve truly neutral monochrome covers
  if (s < 0.08) return [r, g, b];
  const nextS = Math.max(minSat, Math.min(maxSat, s * mult));
  return hslToRgb(h, nextS, l);
}

function ensureReadableAccent(
  r: number,
  g: number,
  b: number,
  scheme: ColorScheme,
): [number, number, number] {
  // Adjust lightness in HSL only so strong saturation is preserved instead of washing out
  const bgLum =
    scheme === 'light'
      ? relativeLuminance(244, 246, 248)
      : relativeLuminance(18, 20, 23);
  const [h, s, initialL] = rgbToHsl(r, g, b);
  let l = initialL;
  const targetS = s < 0.08 ? s : Math.max(0.62, Math.min(0.94, s));

  for (let i = 0; i < 18; i++) {
    const [cr, cg, cb] = hslToRgb(h, targetS, l);
    const lum = relativeLuminance(cr, cg, cb);
    const ratio = (Math.max(lum, bgLum) + 0.05) / (Math.min(lum, bgLum) + 0.05);
    if (ratio >= 4.8) {
      return [cr, cg, cb];
    }
    if (scheme === 'light') {
      if (l <= 0.24) return [cr, cg, cb];
      l = Math.max(0.24, l - 0.04);
    } else {
      if (l >= 0.78) return [cr, cg, cb];
      l = Math.min(0.78, l + 0.04);
    }
  }
  return hslToRgb(h, targetS, l);
}

function pickOnColor(r: number, g: number, b: number): string {
  return relativeLuminance(r, g, b) > 0.34 ? '#121417' : '#F4F6F9';
}

export function pickOnColorHex(hex: string): string {
  const clean = hex.trim().replace('#', '');
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return '#121417';
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return pickOnColor(r, g, b);
}

export async function extractPaletteFromImageUrl(
  url: string,
  scheme: ColorScheme = 'dark',
): Promise<ExtractedPalette> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      try {
        const size = 48;
        const canvas = document.createElement('canvas');
        canvas.width = size;
        canvas.height = size;
        const ctx = canvas.getContext('2d', { willReadFrequently: true });
        if (!ctx) {
          resolve(DEFAULT_PALETTE);
          return;
        }
        ctx.drawImage(img, 0, 0, size, size);
        const { data } = ctx.getImageData(0, 0, size, size);

        // 4-bit quantized histogram heavily favoring saturated mid-tone pixels over neutral grays
        const buckets = new Map<string, { r: number; g: number; b: number; w: number }>();
        for (let i = 0; i < data.length; i += 4) {
          const a = data[i + 3];
          if (a < 180) continue;
          const r = data[i];
          const g = data[i + 1];
          const b = data[i + 2];
          const max = Math.max(r, g, b);
          const min = Math.min(r, g, b);
          const sat = max === 0 ? 0 : (max - min) / max;
          const lum = (max + min) / 510;
          if (lum < 0.06 || lum > 0.96) continue;

          const midLumBoost = 1 - Math.abs(lum - 0.5) * 1.1;
          const key = `${r >> 4}-${g >> 4}-${b >> 4}`;
          const weight = 0.15 + Math.pow(sat, 2.2) * 14.0 * Math.max(0.25, midLumBoost);
          const prev = buckets.get(key);
          if (prev) {
            prev.r += r * weight;
            prev.g += g * weight;
            prev.b += b * weight;
            prev.w += weight;
          } else {
            buckets.set(key, { r: r * weight, g: g * weight, b: b * weight, w: weight });
          }
        }

        const sorted = [...buckets.values()]
          .sort((a, b) => b.w - a.w)
          .map((c) => [c.r / c.w, c.g / c.w, c.b / c.w] as [number, number, number]);

        if (sorted.length === 0) {
          resolve(DEFAULT_PALETTE);
          return;
        }

        const pickDistinct = (list: [number, number, number][]): [number, number, number][] => {
          const out: [number, number, number][] = [list[0]];
          for (let i = 1; i < list.length && out.length < 3; i++) {
            const [r, g, b] = list[i];
            const far = out.every(
              ([er, eg, eb]) => Math.hypot(r - er, g - eg, b - eb) > 48,
            );
            if (far) out.push(list[i]);
          }
          while (out.length < 3) {
            out.push(out.length === 1 ? [104, 152, 196] : [61, 73, 92]);
          }
          return out;
        };

        const [raw1, raw2, raw3] = pickDistinct(sorted);
        const c1 = boostSaturation(raw1[0], raw1[1], raw1[2], 1.35, 0.55, 0.9);
        const c2 = boostSaturation(raw2[0], raw2[1], raw2[2], 1.3, 0.55, 0.9);
        const c3 = boostSaturation(raw3[0], raw3[1], raw3[2], 1.2, 0.35, 0.8);
        const accentBase = boostSaturation(raw1[0], raw1[1], raw1[2], 1.45, 0.62, 0.94);
        const [ar, ag, ab] = ensureReadableAccent(accentBase[0], accentBase[1], accentBase[2], scheme);

        resolve({
          tone1: toHex(c1[0], c1[1], c1[2]),
          tone2: toHex(c2[0], c2[1], c2[2]),
          tone3: toHex(c3[0], c3[1], c3[2]),
          accent: toHex(ar, ag, ab),
          accentOn: pickOnColor(ar, ag, ab),
        });
      } catch {
        resolve(DEFAULT_PALETTE);
      }
    };
    img.onerror = () => resolve(DEFAULT_PALETTE);
    img.src = url;
  });
}

export function extractErrorMessage(err: unknown): string {
  if (!err) return 'Error desconocido';
  if (typeof err === 'string') return err;
  if (typeof err === 'object' && 'message' in err && typeof (err as { message: unknown }).message === 'string') {
    return (err as { message: string }).message;
  }
  return String(err);
}

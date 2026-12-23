export interface ExtractedPalette {
  tone1: string;
  tone2: string;
  tone3: string;
  accent: string;
  accentOn: string;
}

const DEFAULT_PALETTE: ExtractedPalette = {
  tone1: '#D9A566',
  tone2: '#6C7A89',
  tone3: '#313742',
  accent: '#D9A566',
  accentOn: '#1E1608',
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

function ensureReadableOnDark(r: number, g: number, b: number): [number, number, number] {
  // Ensure accent maintains strong contrast against #121417 background
  const bgLum = relativeLuminance(18, 20, 23);
  let [cr, cg, cb] = [r, g, b];
  for (let i = 0; i < 8; i++) {
    const lum = relativeLuminance(cr, cg, cb);
    const ratio = (Math.max(lum, bgLum) + 0.05) / (Math.min(lum, bgLum) + 0.05);
    if (ratio >= 5.2) break;
    cr = cr + (230 - cr) * 0.22;
    cg = cg + (234 - cg) * 0.22;
    cb = cb + (240 - cb) * 0.22;
  }
  return [cr, cg, cb];
}

function pickOnColor(r: number, g: number, b: number): string {
  return relativeLuminance(r, g, b) > 0.36 ? '#14181E' : '#F2F4F7';
}

export async function extractPaletteFromImageUrl(url: string): Promise<ExtractedPalette> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      try {
        const size = 32;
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

        // Simple 4-bit quantized histogram with saturation weighting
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

          const key = `${r >> 4}-${g >> 4}-${b >> 4}`;
          const weight = 1 + sat * 3.5;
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
            out.push(out.length === 1 ? [108, 122, 137] : [49, 55, 66]);
          }
          return out;
        };

        const [c1, c2, c3] = pickDistinct(sorted);
        const [ar, ag, ab] = ensureReadableOnDark(c1[0], c1[1], c1[2]);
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

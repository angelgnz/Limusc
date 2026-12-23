import type { AudioSpecs } from '../types';
import { t } from '../i18n/index.svelte';

export function formatTimeMs(ms: number | null | undefined): string {
  if (!ms || ms < 0 || !Number.isFinite(ms)) return '00:00';
  const totalSecs = Math.floor(ms / 1000);
  const hours = Math.floor(totalSecs / 3600);
  const mins = Math.floor((totalSecs % 3600) / 60);
  const secs = totalSecs % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  if (hours > 0) {
    return `${hours}:${pad(mins)}:${pad(secs)}`;
  }
  return `${pad(mins)}:${pad(secs)}`;
}

export function formatSpecsShort(specs: AudioSpecs | null | undefined): string {
  if (!specs) return 'AUDIO';
  const codec = (specs.codec || 'audio').toUpperCase();
  if (specs.bitDepth && specs.sampleRateHz) {
    const khz = Math.round(specs.sampleRateHz / 1000);
    return `${codec} ${specs.bitDepth}/${khz}`;
  }
  if (specs.bitrateKbps) {
    return `${codec} ${specs.bitrateKbps}k`;
  }
  return codec;
}

export function formatSpecsDetail(specs: AudioSpecs | null | undefined): string {
  if (!specs) return t('format.directAudio');
  const codec = (specs.codec || 'audio').toUpperCase();
  if (specs.bitDepth && specs.sampleRateHz) {
    const khz = (specs.sampleRateHz / 1000).toFixed(specs.sampleRateHz % 1000 === 0 ? 0 : 1);
    return `${codec} ${specs.bitDepth}-bit / ${khz} kHz`;
  }
  if (specs.bitrateKbps) {
    return `${codec} ${specs.bitrateKbps} kbps`;
  }
  return codec;
}

export function formatBitDepthRate(summary: string | null | undefined): string {
  if (!summary) return 'FLAC';
  const parts = summary.split(' ');
  return parts.length > 1 ? parts[1] : summary;
}

export function formatBytes(bytes: number | null | undefined): string {
  if (!bytes || bytes <= 0) return '0 MB';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let idx = 0;
  let val = bytes;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx++;
  }
  return `${val >= 10 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}

export function formatAlbumDuration(tracks: { durationMs: number }[]): string {
  const totalMs = tracks.reduce((acc, t) => acc + (t.durationMs || 0), 0);
  const mins = Math.floor(totalMs / 60000);
  const hrs = Math.floor(mins / 60);
  const rem = mins % 60;
  return hrs > 0 ? `${hrs}h ${rem}m` : `${mins}m`;
}

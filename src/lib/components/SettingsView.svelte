<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import type { ColorScheme, CustomThemeColors, ThemeMode } from '../types';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';

  let customPresets: { name: string; colors: CustomThemeColors }[] = [
    { name: 'Ámbar', colors: { accent: '#E5A855', secondary: '#5DA886', tertiary: '#D98245' } },
    { name: 'Nord Cian', colors: { accent: '#5FC4E8', secondary: '#7DB889', tertiary: '#E0B56C' } },
    { name: 'Esmeralda', colors: { accent: '#3EC48E', secondary: '#64A8D1', tertiary: '#E0A458' } },
    { name: 'Carmesí', colors: { accent: '#E85A6B', secondary: '#6DB39A', tertiary: '#E8A85A' } },
    { name: 'Violeta', colors: { accent: '#A875F5', secondary: '#5ABFA3', tertiary: '#E89B6C' } },
  ];
</script>

<section class="flex h-full flex-col overflow-y-auto p-5">
  <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
    Ajustes
  </h1>

  <div class="mt-5 grid max-w-[780px] gap-4">
    <!-- Themes & Appearance -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Temas y apariencia
      </h2>

      <!-- General Dark / Light option -->
      <div class="mt-3.5 border-b border-[var(--outline-variant)]/60 pb-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          Apariencia general
        </div>
        <div class="mt-2 inline-flex rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label="Apariencia general">
          {#each [
            { id: 'dark', label: 'Dark' },
            { id: 'light', label: 'Light' },
          ] as opt (opt.id)}
            <button
              type="button"
              onclick={() => themeStore.setScheme(opt.id as ColorScheme)}
              class="rounded-[3px] px-3.5 py-1 text-[12px] font-medium transition-colors {themeStore.scheme === opt.id
                ? 'bg-[var(--accent)] text-[var(--accent-on)]'
                : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
            >
              {opt.label}
            </button>
          {/each}
        </div>
      </div>

      <!-- Theme selector: Camaleón / Sistema / Custom -->
      <div class="mt-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          Tema
        </div>
        <div class="mt-2 flex flex-wrap gap-2" role="group" aria-label="Selector de tema">
          {#each [
            { id: 'chameleon', label: 'Camaleón' },
            { id: 'custom', label: 'Custom' },
          ] as item (item.id)}
            <button
              type="button"
              onclick={() => themeStore.setMode(item.id as ThemeMode)}
              class="rounded-[4px] border px-3.5 py-1.5 text-[12px] font-medium transition-colors {themeStore.mode === item.id
                ? 'border-[var(--accent)] bg-[var(--accent)] text-[var(--accent-on)]'
                : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)] hover:border-[var(--outline)]'}"
            >
              {item.label}
            </button>
          {/each}
        </div>

        {#if themeStore.mode === 'chameleon'}
          <div class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3 py-2.5">
            <span class="text-[12px] text-[var(--on-surface-muted)]">
              Extrae colores saturados en tiempo real de la carátula en reproducción.
            </span>
            <div class="flex items-center gap-1.5 limusc-mono-nums text-[11px] text-[var(--on-surface-muted)]">
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-1)" title={themeStore.tone1}></span>
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-2)" title={themeStore.tone2}></span>
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-3)" title={themeStore.tone3}></span>
            </div>
          </div>
        {:else}
          <div class="mt-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-3">
            <div class="grid gap-3 sm:grid-cols-3">
              {#each [
                { key: 'accent', label: 'Acento principal' },
                { key: 'secondary', label: 'Secundario (Local)' },
                { key: 'tertiary', label: 'Terciario (Descarga)' },
              ] as field (field.key)}
                {@const k = field.key as keyof CustomThemeColors}
                <label class="flex items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-2 text-[12px]">
                  <span class="min-w-0 truncate">
                    <span class="block text-[11px] text-[var(--on-surface-muted)]">{field.label}</span>
                    <span class="block text-[11.5px] text-[var(--on-surface)] limusc-mono-nums uppercase">
                      {themeStore.customColors[k]}
                    </span>
                  </span>
                  <input
                    type="color"
                    value={themeStore.customColors[k]}
                    oninput={(e) => themeStore.setCustomColor(k, (e.currentTarget as HTMLInputElement).value)}
                    class="h-7 w-9 shrink-0 cursor-pointer rounded-[2px] border border-[var(--outline-variant)] bg-transparent p-0"
                  />
                </label>
              {/each}
            </div>

            <div class="mt-3 flex flex-wrap items-center gap-1.5">
              <span class="mr-1 text-[11px] text-[var(--on-surface-muted)]">Presets:</span>
              {#each customPresets as preset (preset.name)}
                <button
                  type="button"
                  onclick={() => themeStore.applyCustomPreset(preset.colors)}
                  class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)] hover:border-[var(--outline)]"
                >
                  <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color={preset.colors.accent}></span>
                  {preset.name}
                </button>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>

    <!-- Audio & Downloads -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Motor de audio y almacenamiento local
      </h2>
      <div class="mt-3 grid gap-2 text-[12px] limusc-mono-nums">
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Backend audio</span>
          <span class="text-[var(--on-surface)]">{playbackStore.snapshot.audioBackend}</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Salida nativa</span>
          <span class="text-[var(--secondary)]">{playbackStore.snapshot.outputDriver} · Gapless RAM</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Caché predictiva en disco</span>
          <span class="text-[var(--secondary)]">Desactivada (estricto)</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Directorio de descargas</span>
          <span class="truncate pl-4 text-[var(--on-surface)]">{downloadsStore.diskUsage.downloadsDir || '~/.local/share/limusc/downloads'}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-[var(--on-surface-muted)]">Uso total</span>
          <span class="text-[var(--on-surface)]">
            {downloadsStore.diskUsage.trackCount} pistas · {formatBytes(downloadsStore.diskUsage.totalBytes)}
          </span>
        </div>
      </div>
    </div>

    <!-- Account & Server -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Cuenta y servidor Plex
      </h2>
      <div class="mt-2 text-[12px] text-[var(--on-surface-muted)]">
        Servidor activo:
        <span class="text-[var(--on-surface)]">
          {authStore.session?.activeServer?.name ?? 'Ninguno'}
        </span>
      </div>
      <div class="mt-3 flex flex-wrap gap-2">
        <button
          type="button"
          onclick={async () => {
            await authStore.discoverServers();
            await libraryStore.loadAlbums();
          }}
          class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12px] text-[var(--on-surface)]"
        >
          <Icon name="refresh" size={13} />
          Redescubrir servidores
        </button>
        <button
          type="button"
          onclick={() => authStore.logout()}
          class="flex items-center gap-1.5 rounded-[4px] border border-[var(--error-container)] bg-[var(--error-container)] px-3 py-1.5 text-[12px] text-[var(--on-surface)]"
        >
          <Icon name="log-out" size={13} />
          Cerrar sesión Plex
        </button>
      </div>
    </div>
  </div>
</section>

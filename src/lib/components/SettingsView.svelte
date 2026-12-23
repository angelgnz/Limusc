<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';

  let customPath = $state(themeStore.palettePath);

  async function reloadPalette() {
    await themeStore.reloadSystemPalette(customPath);
  }
</script>

<section class="flex h-full flex-col overflow-y-auto p-5">
  <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
    Ajustes
  </h1>

  <div class="mt-5 grid max-w-[780px] gap-4">
    <!-- Theme panel -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Tema Camaleónico
      </h2>
      <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
        Alterna entre tonos extraídos en tiempo real desde la carátula o una paleta externa de tu entorno Linux (Sway / Hyprland / i3).
      </p>

      <div class="mt-3 flex gap-2">
        <button
          type="button"
          onclick={() => themeStore.setMode('cover')}
          class="rounded-[4px] border px-3 py-1.5 text-[12px] font-medium {themeStore.mode === 'cover'
            ? 'border-[var(--accent)] bg-[var(--accent)] text-[var(--accent-on)]'
            : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'}"
        >
          Modo Carátula
        </button>
        <button
          type="button"
          onclick={() => themeStore.setMode('system')}
          class="rounded-[4px] border px-3 py-1.5 text-[12px] font-medium {themeStore.mode === 'system'
            ? 'border-[var(--accent)] bg-[var(--accent)] text-[var(--accent-on)]'
            : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'}"
        >
          Modo Sistema
        </button>
      </div>

      <div class="mt-3 flex flex-wrap items-center gap-2">
        <input
          type="text"
          bind:value={customPath}
          placeholder="~/.config/tono/palette.json"
          class="min-w-[240px] flex-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-2.5 py-1.5 text-[12px] text-[var(--on-surface)] tono-mono-nums"
        />
        <button
          type="button"
          onclick={reloadPalette}
          class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12px] text-[var(--on-surface)] hover:border-[var(--outline)]"
        >
          <Icon name="refresh" size={13} />
          Recargar
        </button>
      </div>
      {#if themeStore.statusNote}
        <div class="mt-2 text-[11.5px] text-[var(--on-surface-muted)] tono-mono-nums">
          {themeStore.statusNote}
        </div>
      {/if}
    </div>

    <!-- Audio & Downloads -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Motor de audio y almacenamiento local
      </h2>
      <div class="mt-3 grid gap-2 text-[12px] tono-mono-nums">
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
          <span class="truncate pl-4 text-[var(--on-surface)]">{downloadsStore.diskUsage.downloadsDir || '~/.local/share/tono/downloads'}</span>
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

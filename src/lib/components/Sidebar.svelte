<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { ViewId } from '../types';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';

  const navItems: { id: ViewId; label: string; icon: 'disc' | 'library' | 'users' | 'list-music' }[] = [
    { id: 'now-playing', label: 'Reproduciendo', icon: 'disc' },
    { id: 'library', label: 'Biblioteca', icon: 'library' },
    { id: 'artists', label: 'Artistas', icon: 'users' },
    { id: 'albums', label: 'Álbumes', icon: 'disc' },
    { id: 'playlists', label: 'Playlists', icon: 'list-music' },
  ];

  async function handleToggleOffline() {
    await authStore.toggleOfflineOnly();
    await libraryStore.loadAlbums();
  }
</script>

<aside class="hidden w-[212px] shrink-0 flex-col justify-between border-r border-[var(--outline-variant)] bg-[var(--surface-dim)] p-2.5 md:flex">
  <div class="flex flex-col gap-4">
    <nav aria-label="Navegación lateral" class="flex flex-col gap-0.5">
      {#each navItems as item (item.id)}
        {@const active = uiStore.view === item.id || (item.id === 'library' && uiStore.view === 'album-detail')}
        <button
          type="button"
          onclick={() => uiStore.navigate(item.id)}
          class="flex items-center gap-2.5 rounded-[4px] border px-2.5 py-1.5 text-left text-[12.5px] font-medium transition-colors {active
            ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
            : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
        >
          <Icon name={item.icon} size={14} class={active ? 'text-[var(--accent)]' : ''} />
          <span class="truncate">{item.label}</span>
        </button>
      {/each}
    </nav>

    <div class="flex flex-col gap-1 border-t border-[var(--outline-variant)] pt-3">
      <div class="px-2 pb-1 text-[10.5px] font-medium tracking-[0.06em] text-[var(--on-surface-muted)] uppercase">
        Almacenamiento
      </div>
      <button
        type="button"
        onclick={() => uiStore.navigate('downloads')}
        class="flex items-center justify-between rounded-[4px] border px-2.5 py-1.5 text-[12.5px] font-medium transition-colors {uiStore.view === 'downloads'
          ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
          : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
      >
        <span class="flex items-center gap-2">
          <Icon name="hard-drive" size={14} class="text-[var(--secondary)]" />
          <span>Descargas (Local)</span>
        </span>
        <span class="rounded-[3px] bg-[var(--surface-high)] px-1.5 py-0.5 text-[11px] text-[var(--secondary)] limusc-mono-nums">
          {downloadsStore.diskUsage.trackCount}
        </span>
      </button>

      <button
        type="button"
        role="switch"
        aria-checked={authStore.offlineOnly}
        onclick={handleToggleOffline}
        class="mt-1 flex items-center justify-between rounded-[4px] border px-2.5 py-1.5 text-[12px] transition-colors {authStore.offlineOnly
          ? 'border-[var(--tertiary)] bg-[var(--tertiary-container)] text-[var(--on-surface)]'
          : 'border-[var(--outline-variant)] bg-[var(--surface-low)] text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
      >
        <span class="flex items-center gap-2">
          <Icon name="wifi-off" size={13} />
          <span>Solo Offline</span>
        </span>
        <span class="limusc-mono-nums text-[10.5px] font-medium">
          {authStore.offlineOnly ? 'ON' : 'OFF'}
        </span>
      </button>
    </div>
  </div>

  <div class="flex flex-col gap-2 border-t border-[var(--outline-variant)] pt-3">
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-2">
      <div class="flex items-center justify-between text-[11px] text-[var(--on-surface-muted)]">
        <span>Espacio local</span>
        <span class="text-[var(--on-surface)] limusc-mono-nums">
          {formatBytes(downloadsStore.diskUsage.totalBytes)}
        </span>
      </div>
      <div class="mt-1 flex items-center justify-between text-[10.5px] text-[var(--outline)] limusc-mono-nums">
        <span>Audio: {formatBytes(downloadsStore.diskUsage.audioBytes)}</span>
        <span>Carátulas: {formatBytes(downloadsStore.diskUsage.coverCacheBytes)}</span>
      </div>
    </div>

    <button
      type="button"
      onclick={() => uiStore.navigate('settings')}
      class="flex items-center gap-2.5 rounded-[4px] border px-2.5 py-1.5 text-[12.5px] font-medium transition-colors {uiStore.view === 'settings'
        ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
        : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
    >
      <Icon name="settings" size={14} />
      <span>Ajustes</span>
    </button>
  </div>
</aside>

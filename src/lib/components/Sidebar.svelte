<script lang="ts">
  import { t, type MessageKey } from '../i18n/index.svelte';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { ViewId } from '../types';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';

  let syncText = $derived.by(() => {
    if (authStore.offlineOnly) return t('sync.offlineOnly');
    const p = authStore.connectionStatus.plexConnected;
    const j = authStore.connectionStatus.jellyfinConnected;
    if (p && j) return t('sync.both');
    if (p) return authStore.connectionStatus.isLocal ? t('sync.plexLocal') : t('sync.plex');
    if (j) return t('sync.jellyfin');
    return t('sync.disconnected');
  });

  const navItems: { id: ViewId; label: MessageKey; icon: 'disc' | 'library' | 'users' | 'list-music' }[] = [
    { id: 'now-playing', label: 'nav.nowPlaying', icon: 'disc' },
    { id: 'library', label: 'nav.library', icon: 'library' },
    { id: 'artists', label: 'nav.artists', icon: 'users' },
    { id: 'albums', label: 'nav.albums', icon: 'disc' },
    { id: 'playlists', label: 'nav.playlists', icon: 'list-music' },
  ];

  function isNavActive(id: ViewId): boolean {
    return uiStore.view === id || (uiStore.view === 'album-detail' && uiStore.lastListView === id);
  }

  function handleNavClick(id: ViewId) {
    if ((id === 'library' || id === 'albums') && libraryStore.activeArtistFilter) {
      void libraryStore.clearArtistFilter();
    }
    uiStore.navigate(id);
  }

  async function handleToggleOffline() {
    await authStore.toggleOfflineOnly();
    await libraryStore.loadAlbums();
  }
</script>

<aside class="hidden w-[212px] shrink-0 flex-col justify-between border-r border-[var(--outline-variant)] bg-[var(--surface-dim)] p-2.5 md:flex">
  <div class="flex flex-col gap-4">
    <nav aria-label={t('nav.sidebar')} class="flex flex-col gap-0.5">
      {#each navItems as item (item.id)}
        <button
          type="button"
          aria-current={isNavActive(item.id) ? 'page' : undefined}
          onclick={() => handleNavClick(item.id)}
          class="flex items-center gap-2.5 rounded-[4px] border px-2.5 py-1.5 text-left text-[12.5px] font-medium transition-colors {isNavActive(item.id)
            ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
            : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
        >
          <Icon name={item.icon} size={14} class={isNavActive(item.id) ? 'text-[var(--accent)]' : ''} />
          <span class="truncate">{t(item.label)}</span>
        </button>
      {/each}
    </nav>

    <div class="flex flex-col gap-1 border-t border-[var(--outline-variant)] pt-3">
      <div class="px-2 pb-1 text-[11px] font-medium text-[var(--on-surface-muted)]">
        {t('sidebar.storage')}
      </div>
      <button
        type="button"
        aria-current={isNavActive('downloads') ? 'page' : undefined}
        onclick={() => uiStore.navigate('downloads')}
        class="flex items-center justify-between rounded-[4px] border px-2.5 py-1.5 text-[12.5px] font-medium transition-colors {isNavActive('downloads')
          ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
          : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
      >
        <span class="flex items-center gap-2">
          <Icon name="hard-drive" size={14} class="text-[var(--secondary)]" />
          <span>{t('sidebar.localDownloads')}</span>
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
          <span>{t('sidebar.offlineOnly')}</span>
        </span>
        <span class="limusc-mono-nums text-[10.5px] font-medium">
          {authStore.offlineOnly ? t('common.on') : t('common.off')}
        </span>
      </button>
    </div>
  </div>

  <div class="flex flex-col gap-2 border-t border-[var(--outline-variant)] pt-3">
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-2">
      <div class="flex items-center justify-between text-[11px] text-[var(--on-surface-muted)]">
        <span>{t('sidebar.localSpace')}</span>
        <span class="text-[var(--on-surface)] limusc-mono-nums">
          {formatBytes(downloadsStore.diskUsage.totalBytes)}
        </span>
      </div>
      <div class="mt-1 flex items-center justify-between text-[10.5px] text-[var(--outline)] limusc-mono-nums">
        <span>{t('sidebar.audio', { size: formatBytes(downloadsStore.diskUsage.audioBytes) })}</span>
        <span>{t('sidebar.covers', { size: formatBytes(downloadsStore.diskUsage.coverCacheBytes) })}</span>
      </div>
    </div>

    <div
      class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-2 text-[11px] limusc-mono-nums"
      title={authStore.connectionStatus.serverName ?? t('sidebar.syncStatus')}
    >
      <div class="flex items-center gap-1.5 text-[var(--on-surface)]">
        <span
          class="inline-block h-1.5 w-1.5 shrink-0 rounded-full"
          style:background-color={authStore.offlineOnly
            ? 'var(--tertiary)'
            : authStore.connectionStatus.connected
              ? 'var(--secondary)'
              : 'var(--error)'}
        ></span>
        <span class="truncate">{t('sidebar.sync', { status: syncText })}</span>
      </div>
      <div class="mt-1 flex items-center justify-between text-[10.5px] text-[var(--outline)]">
        <span>{t('sidebar.audioOutput')}</span>
        <span class="text-[var(--on-surface-muted)]">{playbackStore.snapshot.outputDriver}</span>
      </div>
    </div>

    <button
      type="button"
      aria-current={uiStore.view === 'settings' ? 'page' : undefined}
      onclick={() => uiStore.navigate('settings')}
      class="flex items-center gap-2.5 rounded-[4px] border px-2.5 py-1.5 text-[12.5px] font-medium transition-colors {uiStore.view === 'settings'
        ? 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]'
        : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
    >
      <Icon name="settings" size={14} />
      <span>{t('nav.settings')}</span>
    </button>
  </div>
</aside>

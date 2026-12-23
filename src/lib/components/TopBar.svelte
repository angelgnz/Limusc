<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { t } from '../i18n/index.svelte';
  import { authStore } from '../stores/auth.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import Icon from './Icon.svelte';

  function handleTabClick(id: 'library' | 'albums' | 'artists' | 'playlists') {
    if ((id === 'library' || id === 'albums') && libraryStore.activeArtistFilter) {
      void libraryStore.clearArtistFilter();
    }
    uiStore.navigate(id);
  }

  function isTabActive(id: string): boolean {
    return uiStore.view === id || (uiStore.view === 'album-detail' && uiStore.lastListView === id);
  }

  async function handleToggleOffline() {
    await authStore.toggleOfflineOnly();
    await libraryStore.loadAlbums();
  }

  function handleWinAction(action: 'min' | 'max' | 'close') {
    try {
      const win = getCurrentWindow();
      if (action === 'min') void win.minimize();
      if (action === 'max') void win.toggleMaximize();
      if (action === 'close') void win.close();
    } catch {
      // ignore outside Tauri
    }
  }
</script>

<header
  data-tauri-drag-region
  class="grid h-11 shrink-0 grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-b border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3 select-none md:grid-cols-[1fr_minmax(0,360px)_1fr]"
>
  <div class="flex min-w-0 items-center gap-2 justify-self-start">
    <div class="flex items-center gap-2 pr-1">
      <span
        class="inline-block h-2 w-2 rounded-[1px] limusc-morph"
        style:background-color="var(--accent)"
      ></span>
      <span class="font-[var(--font-display)] text-[13px] font-bold tracking-[0.06em] text-[var(--on-surface)]">
        LIMUSC
      </span>
      <span class="hidden text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums sm:inline">
        v0.1.0
      </span>
    </div>

    <nav aria-label={t('nav.mainViews')} class="flex items-center gap-1 md:hidden">
      {#each [
        { id: 'library', label: 'nav.library' },
        { id: 'albums', label: 'nav.albums' },
        { id: 'artists', label: 'nav.artists' },
        { id: 'playlists', label: 'nav.playlists' },
      ] as tab (tab.id)}
        <button
          type="button"
          aria-current={isTabActive(tab.id) ? 'page' : undefined}
          onclick={() => handleTabClick(tab.id as 'library' | 'albums' | 'artists' | 'playlists')}
          class="rounded-[4px] border px-2.5 py-1 text-[12px] font-medium transition-colors {isTabActive(tab.id)
            ? 'border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--on-surface)]'
            : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
        >
          {t(tab.label)}
        </button>
      {/each}
    </nav>
  </div>

  <div class="flex w-full justify-center">
    <button
      type="button"
      onclick={() => uiStore.openPalette()}
      class="flex h-7 w-full max-w-[340px] items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 text-[12px] text-[var(--on-surface-muted)] transition-colors hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
    >
      <span class="flex min-w-0 items-center gap-2 truncate">
        <Icon name="search" size={13} />
        <span class="truncate">{t('topbar.search')}</span>
      </span>
      <span class="limusc-kbd shrink-0">Ctrl+K</span>
    </button>
  </div>

  <div class="flex items-center justify-end gap-2 justify-self-end">

    <div class="flex items-center gap-1 md:hidden">
      <button
        type="button"
        aria-label={t('topbar.localDownloads')}
        aria-current={uiStore.view === 'downloads' ? 'page' : undefined}
        title={t('topbar.localDownloads')}
        onclick={() => uiStore.navigate('downloads')}
        class="flex h-7 w-7 items-center justify-center rounded-[4px] border {uiStore.view === 'downloads'
          ? 'border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--secondary)]'
          : 'border-transparent text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
      >
        <Icon name="hard-drive" size={14} />
      </button>
      <button
        type="button"
        role="switch"
        aria-checked={authStore.offlineOnly}
        aria-label={t('topbar.offlineMode')}
        title={authStore.offlineOnly ? t('topbar.offlineOn') : t('topbar.offlineOff')}
        onclick={handleToggleOffline}
        class="flex h-7 w-7 items-center justify-center rounded-[4px] border {authStore.offlineOnly
          ? 'border-[var(--tertiary)] bg-[var(--tertiary-container)] text-[var(--on-surface)]'
          : 'border-transparent text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
      >
        <Icon name="wifi-off" size={14} />
      </button>
    </div>

    <button
      type="button"
      aria-label={t('nav.settings')}
      aria-current={uiStore.view === 'settings' ? 'page' : undefined}
      title={t('topbar.settingsTooltip')}
      onclick={() => uiStore.navigate(uiStore.view === 'settings' ? uiStore.lastListView : 'settings')}
      class="flex h-7 w-7 items-center justify-center rounded-[4px] border {uiStore.view === 'settings'
        ? 'border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--accent)]'
        : 'border-transparent text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
    >
      <Icon name="settings" size={14} />
    </button>

    <button
      type="button"
      onclick={() => (uiStore.queueOpen = !uiStore.queueOpen)}
      aria-label={t('topbar.toggleQueue')}
      aria-expanded={uiStore.queueOpen}
      aria-controls="queue-panel"
      title={t('topbar.upNext')}
      class="flex h-7 w-7 items-center justify-center rounded-[4px] border border-transparent text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]"
    >
      <Icon name="panel-right" size={14} />
    </button>

    <div class="ml-0.5 flex items-center border-l border-[var(--outline-variant)] pl-1.5">
      <button
        type="button"
        onclick={() => handleWinAction('min')}
        aria-label={t('topbar.minimize')}
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)]"
      >
        <Icon name="minimize" size={12} />
      </button>
      <button
        type="button"
        onclick={() => handleWinAction('max')}
        aria-label={t('topbar.maximize')}
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)]"
      >
        <Icon name="maximize" size={11} />
      </button>
      <button
        type="button"
        onclick={() => handleWinAction('close')}
        aria-label={t('topbar.close')}
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--error-container)] hover:text-[var(--error)]"
      >
        <Icon name="close" size={12} />
      </button>
    </div>
  </div>
</header>

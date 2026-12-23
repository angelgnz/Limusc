<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { authStore } from '../stores/auth.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import Icon from './Icon.svelte';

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

  let syncText = $derived.by(() => {
    if (authStore.offlineOnly) return 'Offline Only';
    if (authStore.connectionStatus.connected) {
      return authStore.connectionStatus.isLocal ? 'Connected (Local)' : authStore.connectionStatus.isRelay ? 'Connected (Relay)' : 'Connected';
    }
    return 'Disconnected';
  });
</script>

<header
  data-tauri-drag-region
  class="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3 select-none"
>
  <div class="flex min-w-0 items-center gap-3">
    <div class="flex items-center gap-2 pr-1">
      <span
        class="inline-block h-2 w-2 rounded-[1px] tono-morph"
        style:background-color="var(--accent)"
      ></span>
      <span class="font-[var(--font-display)] text-[13px] font-bold tracking-[0.06em] text-[var(--on-surface)]">
        TONO
      </span>
      <span class="hidden text-[11px] text-[var(--on-surface-muted)] tono-mono-nums sm:inline">
        v0.1.0 · tauri
      </span>
    </div>

    <nav aria-label="Vistas principales" class="flex items-center gap-1">
      {#each [
        { id: 'library', label: 'Biblioteca' },
        { id: 'artists', label: 'Artistas' },
        { id: 'playlists', label: 'Playlists' },
      ] as tab (tab.id)}
        <button
          type="button"
          onclick={() => uiStore.navigate(tab.id as 'library' | 'artists' | 'playlists')}
          class="rounded-[4px] border px-2.5 py-1 text-[12px] font-medium transition-colors {uiStore.view === tab.id || (tab.id === 'library' && uiStore.view === 'album-detail')
            ? 'border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--on-surface)]'
            : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]'}"
        >
          {tab.label}
        </button>
      {/each}
    </nav>
  </div>

  <div class="flex min-w-0 flex-1 items-center justify-end gap-2">
    <button
      type="button"
      onclick={() => uiStore.openPalette()}
      class="flex h-7 w-full max-w-[280px] items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 text-[12px] text-[var(--on-surface-muted)] transition-colors hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
    >
      <span class="flex min-w-0 items-center gap-2 truncate">
        <Icon name="search" size={13} />
        <span class="truncate">Saltar a artista o álbum...</span>
      </span>
      <span class="tono-kbd shrink-0">Ctrl+K</span>
    </button>

    <div
      class="hidden items-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-0.5 lg:flex"
      role="group"
      aria-label="Modo de tema camaleónico"
    >
      <button
        type="button"
        onclick={() => themeStore.setMode('cover')}
        class="flex items-center gap-1.5 rounded-[3px] px-2 py-0.5 text-[11.5px] font-medium tono-morph {themeStore.mode === 'cover'
          ? 'bg-[var(--accent)] text-[var(--accent-on)]'
          : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
      >
        <Icon name="palette" size={12} />
        Modo Carátula
      </button>
      <button
        type="button"
        onclick={() => themeStore.setMode('system')}
        class="flex items-center gap-1.5 rounded-[3px] px-2 py-0.5 text-[11.5px] font-medium tono-morph {themeStore.mode === 'system'
          ? 'bg-[var(--accent)] text-[var(--accent-on)]'
          : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
      >
        <Icon name="refresh" size={12} />
        Modo Sistema
      </button>
    </div>

    <div
      class="hidden items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11px] text-[var(--on-surface-muted)] tono-mono-nums xl:flex"
      title={authStore.connectionStatus.serverName ?? 'Estado de sincronización'}
    >
      <span
        class="inline-block h-1.5 w-1.5 rounded-full"
        style:background-color={authStore.offlineOnly
          ? 'var(--tertiary)'
          : authStore.connectionStatus.connected
            ? 'var(--secondary)'
            : 'var(--error)'}
      ></span>
      <span>Sync: {syncText}</span>
      <span class="text-[var(--outline)]">•</span>
      <span class="text-[var(--on-surface)]">{playbackStore.snapshot.outputDriver}</span>
    </div>

    <button
      type="button"
      onclick={() => (uiStore.queueOpen = !uiStore.queueOpen)}
      aria-label="Alternar cola de reproducción"
      title="Cola Up Next"
      class="flex h-7 w-7 items-center justify-center rounded-[4px] border border-transparent text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]"
    >
      <Icon name="panel-right" size={14} />
    </button>

    <div class="ml-0.5 flex items-center border-l border-[var(--outline-variant)] pl-1.5">
      <button
        type="button"
        onclick={() => handleWinAction('min')}
        aria-label="Minimizar ventana"
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)]"
      >
        <Icon name="minimize" size={12} />
      </button>
      <button
        type="button"
        onclick={() => handleWinAction('max')}
        aria-label="Maximizar ventana"
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)]"
      >
        <Icon name="maximize" size={11} />
      </button>
      <button
        type="button"
        onclick={() => handleWinAction('close')}
        aria-label="Cerrar ventana"
        class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--error-container)] hover:text-[var(--error)]"
      >
        <Icon name="close" size={12} />
      </button>
    </div>
  </div>
</header>

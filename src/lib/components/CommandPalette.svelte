<script lang="ts">
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, Playlist, Track } from '../types';
  import { formatBitDepthRate } from '../utils/format';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte';

  let dialogEl: HTMLDialogElement | undefined = $state();
  let inputEl: HTMLInputElement | undefined = $state();
  let resultsEl: HTMLDivElement | undefined = $state();
  let listEl: HTMLUListElement | undefined = $state();
  let query = $state('');
  let selectedIdx = $state(0);
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;

  type PaletteItem =
    | { kind: 'album'; album: Album }
    | { kind: 'track'; track: Track }
    | { kind: 'playlist'; playlist: Playlist }
    | { kind: 'action'; id: 'toggle-mini' | 'open-settings' | 'open-shortcuts'; label: string; hint: string };

  let items = $derived.by<PaletteItem[]>(() => {
    const out: PaletteItem[] = [];
    const q = query.trim().toLowerCase();

    if (q.length === 0) {
      for (const a of libraryStore.albums.slice(0, 5)) {
        out.push({ kind: 'album', album: a });
      }
    } else {
      for (const a of libraryStore.searchResults.albums) {
        out.push({ kind: 'album', album: a });
      }
      for (const tr of libraryStore.searchResults.tracks) {
        out.push({ kind: 'track', track: tr });
      }
      for (const p of libraryStore.searchResults.playlists) {
        out.push({ kind: 'playlist', playlist: p });
      }
    }

    out.push({
      kind: 'action',
      id: 'toggle-mini',
      label: uiStore.miniPlayer ? t('palette.exitMini') : t('palette.enterMini'),
      hint: 'Ctrl+M',
    });
    out.push({
      kind: 'action',
      id: 'open-settings',
      label: t('palette.openSettings'),
      hint: 'Ctrl+,',
    });
    out.push({
      kind: 'action',
      id: 'open-shortcuts',
      label: t('palette.openShortcuts'),
      hint: '?',
    });
    return out;
  });

  $effect(() => {
    if (!dialogEl) return;
    if (uiStore.commandPaletteOpen && !dialogEl.open) {
      query = '';
      selectedIdx = 0;
      if (resultsEl) resultsEl.scrollTop = 0;
      dialogEl.showModal();
      queueMicrotask(() => inputEl?.focus());
    } else if (!uiStore.commandPaletteOpen && dialogEl.open) {
      dialogEl.close();
    }
  });

  function onClose() {
    if (debounceTimer) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
    if (dialogEl) dialogEl.returnValue = '';
    uiStore.closePalette();
  }

  // Fallback light-dismiss for WebKitGTK where `closedby="any"` may be absent
  let pressedOutside = false;
  function isOutside(e: PointerEvent): boolean {
    if (!dialogEl) return false;
    const r = dialogEl.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  }

  function albumCover(album: Album): string | null {
    return libraryStore.getCoverUrl(album.coverPath, album.thumbKey);
  }

  function handleQueryInput(e: Event) {
    query = (e.currentTarget as HTMLInputElement).value;
    selectedIdx = 0;
    if (resultsEl) resultsEl.scrollTop = 0;
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      void libraryStore.search(query);
    }, 180);
  }

  function selectByKeyboard(nextIdx: number) {
    selectedIdx = nextIdx;
    const itemEl = listEl?.children[nextIdx] as HTMLElement | undefined;
    itemEl?.scrollIntoView({ block: 'nearest' });
  }

  function executeItem(item: PaletteItem) {
    if (item.kind === 'album') {
      void libraryStore.openAlbum(item.album);
      uiStore.navigate('album-detail');
      uiStore.closePalette();
    } else if (item.kind === 'track') {
      void playbackStore.playTrack(item.track);
      uiStore.closePalette();
    } else if (item.kind === 'playlist') {
      void libraryStore.openPlaylist(item.playlist);
      uiStore.navigate('playlist-detail');
      uiStore.closePalette();
    } else if (item.id === 'toggle-mini') {
      void uiStore.toggleMiniPlayer();
      uiStore.closePalette();
    } else if (item.id === 'open-settings') {
      uiStore.navigate('settings');
      uiStore.closePalette();
    } else if (item.id === 'open-shortcuts') {
      uiStore.openShortcuts();
    }
  }

  function handlePaletteKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      dialogEl?.close();
      uiStore.closePalette();
      return;
    }
    if (e.key === 'ArrowDown' || (e.key === 'j' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      selectByKeyboard(Math.min(items.length - 1, selectedIdx + 1));
    } else if (e.key === 'ArrowUp' || (e.key === 'k' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      selectByKeyboard(Math.max(0, selectedIdx - 1));
    } else if (e.key === 'Enter' && !e.isComposing) {
      e.preventDefault();
      const target = items[selectedIdx];
      if (target) executeItem(target);
    } else if (e.key === 'd' && document.activeElement !== inputEl) {
      const target = items[selectedIdx];
      if (target?.kind === 'album') {
        e.preventDefault();
        void downloadsStore.downloadAlbum(target.album);
        uiStore.showToast(t('toast.downloadQueued', { title: target.album.title }));
      } else if (target?.kind === 'track') {
        e.preventDefault();
        void downloadsStore.downloadTrack(target.track);
        uiStore.showToast(t('toast.downloadQueued', { title: target.track.title }));
      }
    }
  }
</script>

<!-- Native modal dialog (no role="dialog" / aria-modal required per Modern Web Guidance) -->
<dialog
  bind:this={dialogEl}
  aria-labelledby="palette-heading"
  {...({ closedby: 'any' } as Record<string, string>)}
  onclose={onClose}
  onpointerdown={(e) => {
    pressedOutside = isOutside(e);
  }}
  onpointerup={(e) => {
    if (pressedOutside && isOutside(e) && dialogEl) dialogEl.close();
  }}
  onkeydown={handlePaletteKey}
  class="limusc-dialog"
>
  <h1 id="palette-heading" class="sr-only">{t('palette.title')}</h1>

  <div class="flex items-center gap-2.5 border-b border-[var(--outline-variant)] px-3.5 py-2.5">
    <Icon name="terminal" size={15} class="shrink-0 text-[var(--on-surface-muted)]" />
    <input
      bind:this={inputEl}
      type="search"
      value={query}
      oninput={handleQueryInput}
      aria-label={t('palette.searchLabel')}
      placeholder={t('palette.placeholder')}
      autocomplete="off"
      class="w-full bg-transparent text-[13.5px] text-[var(--on-surface)] placeholder:text-[var(--outline)]"
    />
    <button
      type="button"
      onclick={() => dialogEl?.close()}
      class="limusc-kbd shrink-0 cursor-pointer hover:border-[var(--outline)]"
    >
      Esc
    </button>
  </div>

  <div bind:this={resultsEl} class="max-h-[380px] overflow-y-auto p-2">
    <div class="flex items-center justify-between px-2 py-1 text-[11px] font-medium text-[var(--outline)] limusc-mono-nums">
      <span>{t('palette.matches')}</span>
      <span>{t('palette.results', { count: items.length })}</span>
    </div>

    <ul bind:this={listEl} class="flex flex-col gap-0.5">
      {#each items as item, idx (idx)}
        <li>
          <button
            type="button"
            onclick={() => executeItem(item)}
            onmouseenter={() => (selectedIdx = idx)}
            class="flex w-full items-center justify-between gap-3 rounded-[4px] border-l-2 px-2.5 py-2 text-left transition-colors {idx === selectedIdx
              ? 'bg-[var(--surface)] text-[var(--on-surface)]'
              : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)]'}"
            style:border-left-color={idx === selectedIdx ? 'var(--accent)' : 'transparent'}
          >
            {#if item.kind === 'album'}
              <div class="flex min-w-0 items-center gap-3">
                <div class="h-9 w-9 shrink-0 overflow-hidden rounded-[2px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
                  {#if albumCover(item.album)}
                    <img src={albumCover(item.album)} alt={item.album.title} width="36" height="36" class="h-full w-full object-cover" />
                  {:else}
                    <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
                      <Icon name="disc" size={14} />
                    </div>
                  {/if}
                </div>
                <div class="min-w-0">
                  <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{item.album.title}</div>
                  <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                    {item.album.artistName} {item.album.year ? `· ${item.album.year}` : ''}
                  </div>
                </div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                {#if idx === selectedIdx}
                  <span class="rounded-[3px] bg-[var(--tertiary)] px-1.5 py-0.5 text-[10.5px] font-medium text-[var(--tertiary-on)] limusc-mono-nums">
                    {t('palette.hintOffline')}
                  </span>
                  <span class="rounded-[3px] bg-[var(--primary)] px-1.5 py-0.5 text-[10.5px] font-semibold text-[var(--on-primary)] limusc-mono-nums">
                    Enter
                  </span>
                {:else}
                  <span class="text-[11px] text-[var(--outline)] limusc-mono-nums">
                    {formatBitDepthRate(item.album.codecSummary)}
                  </span>
                {/if}
              </div>
            {:else if item.kind === 'track'}
              <div class="flex min-w-0 items-center gap-3">
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-[2px] border border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--on-surface-muted)]">
                  <Icon name="play" size={12} />
                </div>
                <div class="min-w-0">
                  <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{item.track.title}</div>
                  <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                    {item.track.artistName} · {item.track.albumTitle}
                  </div>
                </div>
              </div>
              <span class="shrink-0 text-[11px] text-[var(--secondary)] limusc-mono-nums">
                {item.track.isLocal ? t('common.local') : t('palette.trackRemote')}
              </span>
            {:else if item.kind === 'playlist'}
              <div class="flex min-w-0 items-center gap-3">
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-[2px] border border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--on-surface-muted)]">
                  <Icon name="list-music" size={14} />
                </div>
                <div class="min-w-0">
                  <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{item.playlist.title}</div>
                  <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                    {t('common.tracks', { count: item.playlist.leafCount })}
                  </div>
                </div>
              </div>
              <span class="shrink-0 text-[11px] text-[var(--secondary)]">{t('palette.playlist')}</span>
            {:else}
              <div class="flex min-w-0 items-center gap-2.5">
                <Icon
                  name={item.id === 'open-settings' ? 'settings' : item.id === 'open-shortcuts' ? 'keyboard' : 'refresh'}
                  size={13}
                  class="shrink-0 text-[var(--on-surface-muted)]"
                />
                <span class="truncate text-[12px] text-[var(--on-surface)]">{item.label}</span>
              </div>
              <span class="shrink-0 text-[10.5px] text-[var(--outline)] limusc-mono-nums">{item.hint}</span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  </div>

  <div class="flex items-center justify-between border-t border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3.5 py-2 text-[11px] text-[var(--on-surface-muted)]">
    <div class="flex items-center gap-2.5">
      <span class="flex items-center gap-1"><span class="limusc-kbd">j/k</span> {t('view.hintNavigate')}</span>
      <span class="flex items-center gap-1"><span class="limusc-kbd">Enter</span> {t('view.hintPlay')}</span>
      <span class="flex items-center gap-1"><span class="limusc-kbd">d</span> {t('view.hintDownload')}</span>
    </div>
    <span class="limusc-mono-nums text-[var(--outline)]">
      {t('palette.theme', {
        mode: themeStore.mode === 'chameleon' ? t('settings.chameleon') : t('settings.custom'),
        scheme: themeStore.scheme === 'light' ? t('settings.light') : t('settings.dark'),
      })}
    </span>
  </div>
</dialog>

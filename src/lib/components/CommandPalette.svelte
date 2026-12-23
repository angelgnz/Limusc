<script lang="ts">
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, Playlist, Track } from '../types';
  import { formatBitDepthRate } from '../utils/format';
  import Icon from './Icon.svelte';

  let dialogEl: HTMLDialogElement | undefined = $state();
  let inputEl: HTMLInputElement | undefined = $state();
  let query = $state('');
  let selectedIdx = $state(0);
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;

  type PaletteItem =
    | { kind: 'album'; album: Album }
    | { kind: 'track'; track: Track }
    | { kind: 'playlist'; playlist: Playlist }
    | { kind: 'action'; id: 'reload-palette' | 'toggle-mini' | 'toggle-offline'; label: string; hint: string };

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
      for (const t of libraryStore.searchResults.tracks) {
        out.push({ kind: 'track', track: t });
      }
      for (const p of libraryStore.searchResults.playlists) {
        out.push({ kind: 'playlist', playlist: p });
      }
    }

    out.push({
      kind: 'action',
      id: 'reload-palette',
      label: `Recargar paleta externa: ${themeStore.palettePath}`,
      hint: 'CSS Variables Live',
    });
    out.push({
      kind: 'action',
      id: 'toggle-mini',
      label: uiStore.miniPlayer ? 'Salir de modo Mini-Player' : 'Activar modo Mini-Player',
      hint: 'Ctrl+M',
    });
    return out;
  });

  $effect(() => {
    if (!dialogEl) return;
    if (uiStore.commandPaletteOpen && !dialogEl.open) {
      query = '';
      selectedIdx = 0;
      dialogEl.showModal();
      queueMicrotask(() => inputEl?.focus());
    } else if (!uiStore.commandPaletteOpen && dialogEl.open) {
      dialogEl.close();
    }
  });

  function onClose() {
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

  function handleQueryInput(e: Event) {
    query = (e.currentTarget as HTMLInputElement).value;
    selectedIdx = 0;
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      void libraryStore.search(query);
    }, 180);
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
    } else if (item.id === 'reload-palette') {
      void themeStore.setMode('system');
      uiStore.showToast(`Paleta recargada desde ${themeStore.palettePath}`);
      uiStore.closePalette();
    } else if (item.id === 'toggle-mini') {
      void uiStore.toggleMiniPlayer();
      uiStore.closePalette();
    }
  }

  function handlePaletteKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || (e.key === 'j' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      selectedIdx = Math.min(items.length - 1, selectedIdx + 1);
    } else if (e.key === 'ArrowUp' || (e.key === 'k' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      selectedIdx = Math.max(0, selectedIdx - 1);
    } else if (e.key === 'Enter' && !e.isComposing) {
      e.preventDefault();
      const target = items[selectedIdx];
      if (target) executeItem(target);
    } else if (e.key === 'd' && document.activeElement !== inputEl) {
      const target = items[selectedIdx];
      if (target?.kind === 'album') {
        e.preventDefault();
        void downloadsStore.downloadAlbum(target.album);
        uiStore.showToast(`Descarga encolada: ${target.album.title}`);
      } else if (target?.kind === 'track') {
        e.preventDefault();
        void downloadsStore.downloadTrack(target.track);
        uiStore.showToast(`Descarga encolada: ${target.track.title}`);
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
  class="tono-dialog"
>
  <h1 id="palette-heading" class="sr-only">Paleta de comandos</h1>

  <div class="flex items-center gap-2.5 border-b border-[var(--outline-variant)] px-3.5 py-2.5">
    <Icon name="terminal" size={15} class="shrink-0 text-[var(--on-surface-muted)]" />
    <input
      bind:this={inputEl}
      type="search"
      value={query}
      oninput={handleQueryInput}
      placeholder="Buscar artista, álbum, pista o acción..."
      autocomplete="off"
      class="w-full bg-transparent text-[13.5px] text-[var(--on-surface)] placeholder:text-[var(--outline)] focus:outline-none"
    />
    <button
      type="button"
      onclick={() => dialogEl?.close()}
      class="tono-kbd shrink-0 cursor-pointer hover:border-[var(--outline)]"
    >
      Esc
    </button>
  </div>

  <div class="max-h-[380px] overflow-y-auto p-2">
    <div class="flex items-center justify-between px-2 py-1 text-[10.5px] font-medium tracking-[0.06em] text-[var(--outline)] uppercase tono-mono-nums">
      <span>Coincidencias</span>
      <span>{items.length} resultados</span>
    </div>

    <ul class="flex flex-col gap-0.5">
      {#each items as item, idx (idx)}
        {@const active = idx === selectedIdx}
        <li>
          <button
            type="button"
            onclick={() => executeItem(item)}
            onmouseenter={() => (selectedIdx = idx)}
            class="flex w-full items-center justify-between gap-3 rounded-[4px] border-l-2 px-2.5 py-2 text-left transition-colors {active
              ? 'bg-[var(--surface)] text-[var(--on-surface)]'
              : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface-low)]'}"
            style:border-left-color={active ? 'var(--accent)' : 'transparent'}
          >
            {#if item.kind === 'album'}
              {@const cover = libraryStore.getCoverUrl(item.album.coverPath, item.album.thumbKey)}
              <div class="flex min-w-0 items-center gap-3">
                <div class="h-9 w-9 shrink-0 overflow-hidden rounded-[2px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
                  {#if cover}
                    <img src={cover} alt={item.album.title} class="h-full w-full object-cover" />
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
                {#if active}
                  <span class="rounded-[3px] bg-[var(--tertiary)] px-1.5 py-0.5 text-[10.5px] font-medium text-[var(--tertiary-on)] tono-mono-nums">
                    d · offline
                  </span>
                  <span class="rounded-[3px] bg-[var(--primary)] px-1.5 py-0.5 text-[10.5px] font-semibold text-[var(--on-primary)] tono-mono-nums">
                    Enter
                  </span>
                {:else}
                  <span class="text-[11px] text-[var(--outline)] tono-mono-nums">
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
              <span class="shrink-0 text-[11px] text-[var(--secondary)] tono-mono-nums">
                {item.track.isLocal ? 'Local' : 'Direct'}
              </span>
            {:else if item.kind === 'playlist'}
              <div class="flex min-w-0 items-center gap-3">
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-[2px] border border-[var(--outline-variant)] bg-[var(--surface-high)] text-[var(--on-surface-muted)]">
                  <Icon name="list-music" size={14} />
                </div>
                <div class="min-w-0">
                  <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{item.playlist.title}</div>
                  <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                    {item.playlist.leafCount} pistas
                  </div>
                </div>
              </div>
              <span class="shrink-0 text-[11px] text-[var(--secondary)]">Playlist</span>
            {:else}
              <div class="flex min-w-0 items-center gap-2.5">
                <Icon name="refresh" size={13} class="shrink-0 text-[var(--on-surface-muted)]" />
                <span class="truncate text-[12px] text-[var(--on-surface)]">{item.label}</span>
              </div>
              <span class="shrink-0 text-[10.5px] text-[var(--outline)] tono-mono-nums">{item.hint}</span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  </div>

  <div class="flex items-center justify-between border-t border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3.5 py-2 text-[11px] text-[var(--on-surface-muted)]">
    <div class="flex items-center gap-2.5">
      <span class="flex items-center gap-1"><span class="tono-kbd">j/k</span> navegar</span>
      <span class="flex items-center gap-1"><span class="tono-kbd">Enter</span> reproducir</span>
      <span class="flex items-center gap-1"><span class="tono-kbd">d</span> descarga</span>
    </div>
    <span class="tono-mono-nums text-[var(--outline)]">
      {themeStore.mode === 'system' ? 'Modo Sistema activo' : 'Modo Carátula activo'}
    </span>
  </div>
</dialog>

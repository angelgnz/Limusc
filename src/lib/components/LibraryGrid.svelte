<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { dragStore } from '../stores/drag.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, ProviderFilter } from '../types';
  import { formatBitDepthRate } from '../utils/format';
  import Icon from './Icon.svelte';

  interface Props {
    albums: Album[];
    heading?: string;
    subtitle?: string;
  }

  let { albums, heading = 'Biblioteca', subtitle }: Props = $props();

  let offlineCount = $derived(albums.filter((a) => a.isDownloaded || a.downloadedCount > 0).length);
  let playingAlbumKey = $derived(playbackStore.currentTrack?.albumRatingKey ?? null);

  function openAlbum(album: Album, idx: number) {
    uiStore.cursorIndex = idx;
    void libraryStore.openAlbum(album);
    uiStore.navigate('album-detail');
  }

  function handleDownloadToggle(e: MouseEvent, album: Album) {
    e.stopPropagation();
    if (album.isDownloaded) {
      void downloadsStore.removeAlbum(album.ratingKey).then(() => libraryStore.loadAlbums());
    } else {
      void downloadsStore.downloadAlbum(album);
      uiStore.showToast(`Encolado para descarga: ${album.title}`);
    }
  }
</script>

<section class="flex h-full flex-col overflow-hidden">
  <div class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-[var(--outline-variant)] px-5 py-3.5">
    <div class="flex items-baseline gap-3">
      <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
        {heading}
      </h1>
      <span class="text-[12px] text-[var(--on-surface-muted)] limusc-mono-nums">
        {subtitle ?? `${albums.length} álbumes · ${offlineCount} offline`}
      </span>
    </div>

    <div class="flex flex-wrap items-center gap-2.5">
      {#if authStore.hasBothProviders}
        <div class="flex items-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-0.5 text-[11px]" role="group" aria-label="Filtrar proveedor">
          {#each [
            { id: 'all', label: 'Todos' },
            { id: 'plex', label: 'Plex' },
            { id: 'jellyfin', label: 'Jellyfin' },
          ] as opt (opt.id)}
            <button
              type="button"
              onclick={() => libraryStore.setProviderFilter(opt.id as ProviderFilter)}
              class="rounded-[3px] px-2 py-0.5 font-medium transition-colors {libraryStore.providerFilter === opt.id
                ? 'bg-[var(--accent)] text-[var(--accent-on)]'
                : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
            >
              {opt.label}
            </button>
          {/each}
        </div>
      {/if}

      <div class="flex items-center gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
        <span>{themeStore.modeLabel} · 3 tonos:</span>
        <span class="flex items-center gap-1" aria-hidden="true">
          <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color="var(--tone-1)"></span>
          <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color="var(--tone-2)"></span>
          <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color="var(--tone-3)"></span>
        </span>
      </div>

      <div class="hidden items-center gap-2 text-[11px] text-[var(--on-surface-muted)] sm:flex">
        <span class="limusc-kbd">j/k</span><span>mover</span>
        <span class="limusc-kbd">d</span><span>descarga</span>
        <span class="limusc-kbd">Enter</span><span>abrir</span>
      </div>
    </div>
  </div>

  <div class="flex-1 overflow-y-auto px-5 py-4">
    {#if libraryStore.loading && albums.length === 0}
      <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
        {#each Array(10) as _, i (i)}
          <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-2.5">
            <div class="aspect-square w-full rounded-[2px] bg-[var(--surface)]"></div>
            <div class="mt-2.5 h-3.5 w-3/4 rounded-[2px] bg-[var(--surface)]"></div>
            <div class="mt-1.5 h-3 w-1/2 rounded-[2px] bg-[var(--surface)]"></div>
          </div>
        {/each}
      </div>
    {:else if albums.length === 0}
      <div class="flex flex-col items-center justify-center rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-6 py-16 text-center">
        <Icon name="disc" size={28} class="text-[var(--outline)]" />
        <p class="mt-3 text-[13.5px] font-medium text-[var(--on-surface)]">No hay álbumes disponibles</p>
        <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">
          Si estás en modo Solo Offline, desactívalo en el panel lateral para navegar tu biblioteca Plex o descarga álbumes para escucharlos localmente.
        </p>
      </div>
    {:else}
      <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
        {#each albums as album, idx (album.ratingKey)}
          {@const focused = uiStore.cursorIndex === idx}
          {@const isPlaying = playingAlbumKey === album.ratingKey}
          {@const coverUrl = libraryStore.getCoverUrl(album.coverPath, album.thumbKey)}
          <div
            role="button"
            tabindex="0"
            onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'album', album })}
            onclick={() => {
              if (dragStore.consumeRecentDrag()) return;
              openAlbum(album, idx);
            }}
            oncontextmenu={(e) => {
              e.preventDefault();
              uiStore.cursorIndex = idx;
              uiStore.openActionMenu({ kind: 'album', album, x: e.clientX, y: e.clientY });
            }}
            onkeydown={(e) => {
              if (e.key === 'Enter') openAlbum(album, idx);
            }}
            onmouseenter={() => (uiStore.cursorIndex = idx)}
            class="limusc-draggable group flex cursor-pointer flex-col rounded-[4px] border p-2.5 text-left transition-[border-color,background-color] duration-[80ms] {focused
              ? 'bg-[var(--surface)]'
              : 'border-[var(--outline-variant)] bg-[var(--surface-low)] hover:border-[var(--outline)]'}"
            style:border-color={focused ? 'var(--accent)' : undefined}
          >
            <div class="relative aspect-square w-full overflow-hidden rounded-[2px] bg-[var(--surface-high)]">
              {#if coverUrl}
                <img
                  src={coverUrl}
                  alt={album.title}
                  loading="lazy"
                  draggable="false"
                  class="h-full w-full object-cover"
                />
              {:else}
                <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
                  <Icon name="disc" size={32} />
                </div>
              {/if}

              <button
                type="button"
                data-no-drag
                onclick={(e) => handleDownloadToggle(e, album)}
                aria-label={album.isDownloaded ? `Eliminar descarga de ${album.title}` : `Descargar ${album.title}`}
                title={album.isDownloaded ? 'Descargado localmente (clic para eliminar)' : 'Descargar álbum (d)'}
                class="absolute top-1.5 right-1.5 flex items-center gap-1 rounded-[3px] border px-1.5 py-0.5 text-[10.5px] font-medium limusc-mono-nums transition-opacity {album.isDownloaded || album.downloadedCount > 0
                  ? 'border-[var(--tertiary)] bg-[var(--tertiary)] text-[var(--tertiary-on)] opacity-100'
                  : 'border-[var(--outline-variant)] bg-[var(--surface-dim)]/90 text-[var(--on-surface)] opacity-0 group-hover:opacity-100'}"
              >
                <Icon name={album.isDownloaded ? 'check' : 'download'} size={10} />
                <span>d</span>
              </button>
            </div>

            <div class="mt-2.5 flex min-w-0 flex-1 flex-col">
              <div class="truncate font-[var(--font-display)] text-[13.5px] font-semibold text-[var(--on-surface)]">
                {album.title}
              </div>
              <div class="truncate text-[12px] text-[var(--on-surface-muted)]">
                {album.artistName}
              </div>

              <div class="mt-2 flex items-center justify-between border-t border-[var(--outline-variant)]/70 pt-1.5 text-[10.5px] limusc-mono-nums">
                <span class="flex items-center gap-1.5 text-[var(--on-surface-muted)]">
                  <span>{album.year ?? '—'}</span>
                  {#if authStore.hasBothProviders}
                    <span class="rounded-[2px] border border-[var(--outline-variant)] px-1 text-[9px] uppercase text-[var(--on-surface-muted)]">
                      {album.provider === 'jellyfin' ? 'JF' : 'PX'}
                    </span>
                  {/if}
                </span>
                {#if isPlaying}
                  <span class="font-semibold" style:color="var(--accent)">SONANDO</span>
                {:else if album.isDownloaded}
                  <span class="text-[var(--secondary)]">LOCAL</span>
                {:else}
                  <span class="text-[var(--on-surface-muted)]">{formatBitDepthRate(album.codecSummary)}</span>
                {/if}
              </div>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</section>

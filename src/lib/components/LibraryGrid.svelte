<script lang="ts">
  import { onMount } from 'svelte';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { dragStore } from '../stores/drag.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, ProviderFilter } from '../types';
  import { coverImg } from '../utils/coverImg';
  import { formatBitDepthRate } from '../utils/format';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte';

  interface Props {
    albums: Album[];
    heading?: string;
    subtitle?: string;
    retry?: () => void;
  }

  let { albums, heading, subtitle, retry }: Props = $props();

  let offlineCount = $derived(albums.filter((a) => a.isDownloaded || a.downloadedCount > 0).length);
  let playingAlbumKey = $derived(playbackStore.currentTrack?.albumRatingKey ?? null);
  let showLoading = $derived(Boolean(retry) && libraryStore.albumsLoading && albums.length === 0);
  let showError = $derived(Boolean(retry) && Boolean(libraryStore.albumsError) && albums.length === 0);

  // Row-based windowing: only rows near the viewport are rendered.
  const GAP = 14;
  const OVERSCAN_ROWS = 3;
  let scroller = $state<HTMLDivElement>();
  let gridEl = $state<HTMLDivElement>();
  let scrollTop = $state(0);
  let viewportH = $state(800);
  let viewportW = $state(1280);
  let rowH = $state(300);

  let scrollRafId: number | null = null;
  let measureRafId: number | null = null;
  let scrollIdleTimer: ReturnType<typeof setTimeout> | null = null;
  let isScrolling = false;
  let measuredLayoutKey = '';

  let columns = $derived(viewportW >= 1280 ? 5 : viewportW >= 768 ? 4 : viewportW >= 640 ? 3 : 2);
  let totalRows = $derived(Math.ceil(albums.length / columns));
  let clampedScrollTop = $derived(Math.min(scrollTop, Math.max(0, totalRows * rowH - viewportH)));
  let firstRow = $derived(Math.max(0, Math.floor(clampedScrollTop / rowH) - OVERSCAN_ROWS));
  let lastRow = $derived(Math.min(totalRows, Math.ceil((clampedScrollTop + viewportH) / rowH) + OVERSCAN_ROWS));
  let startIdx = $derived(firstRow * columns);
  let visibleAlbums = $derived(albums.slice(startIdx, lastRow * columns));
  let padTop = $derived(firstRow * rowH);
  let padBottom = $derived(Math.max(0, (totalRows - lastRow) * rowH));

  function handleScroll() {
    isScrolling = true;
    if (scrollIdleTimer) clearTimeout(scrollIdleTimer);
    scrollIdleTimer = setTimeout(() => {
      isScrolling = false;
      scrollIdleTimer = null;
    }, 120);

    if (scrollRafId !== null) return;
    scrollRafId = requestAnimationFrame(() => {
      scrollRafId = null;
      if (!scroller) return;
      scrollTop = scroller.scrollTop;
    });
  }

  function scheduleRowMeasure() {
    if (measureRafId !== null) return;
    measureRafId = requestAnimationFrame(() => {
      measureRafId = null;
      if (!scroller) return;
      const card = gridEl?.firstElementChild as HTMLElement | null;
      if (!card) return;
      const key = `${scroller.clientWidth}:${columns}`;
      if (key === measuredLayoutKey) return;
      const h = Math.round(card.getBoundingClientRect().height);
      if (h > 0) {
        measuredLayoutKey = key;
        rowH = h + GAP;
      }
    });
  }

  function syncLayout() {
    if (!scroller) return;
    viewportH = scroller.clientHeight || 800;
    viewportW = window.innerWidth;
    scheduleRowMeasure();
  }

  onMount(() => {
    syncLayout();
    const ro = new ResizeObserver(syncLayout);
    if (scroller) ro.observe(scroller);
    window.addEventListener('resize', syncLayout);
    return () => {
      ro.disconnect();
      window.removeEventListener('resize', syncLayout);
      if (scrollRafId !== null) cancelAnimationFrame(scrollRafId);
      if (measureRafId !== null) cancelAnimationFrame(measureRafId);
      if (scrollIdleTimer) clearTimeout(scrollIdleTimer);
    };
  });

  $effect(() => {
    if (albums.length > 0 && measuredLayoutKey === '') {
      scheduleRowMeasure();
    }
  });

  function openAlbum(album: Album, idx: number) {
    uiStore.cursorIndex = idx;
    void libraryStore.openAlbum(album);
    uiStore.navigate('album-detail');
  }

  function coverFor(album: Album): string | null {
    return libraryStore.getCoverUrl(album.coverPath, album.thumbKey);
  }

  function handleDownloadToggle(e: MouseEvent, album: Album) {
    e.stopPropagation();
    if (album.isDownloaded) {
      void downloadsStore.removeAlbum(album.ratingKey).then(() => libraryStore.loadAlbums());
    } else {
      void downloadsStore.downloadAlbum(album);
      uiStore.showToast(t('toast.downloadQueued', { title: album.title }));
    }
  }
</script>

<section class="flex h-full flex-col overflow-hidden">
  <div class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-[var(--outline-variant)] px-5 py-3.5">
    <div class="flex items-baseline gap-3">
      <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
        {heading ?? t('nav.library')}
      </h1>
      <span class="text-[12px] text-[var(--on-surface-muted)] limusc-mono-nums">
        {subtitle ?? `${t('common.albums', { count: albums.length })} · ${t('common.offlineCount', { count: offlineCount })}`}
      </span>
    </div>

    <div class="flex flex-wrap items-center gap-2.5">
      {#if retry && libraryStore.activeArtistFilter}
        <div class="flex items-center gap-2 rounded-[4px] border border-[var(--accent)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]">
          <span class="truncate">{t('view.artistFilter')} <strong>{libraryStore.activeArtistFilter.title}</strong></span>
          <button
            type="button"
            onclick={() => void libraryStore.clearArtistFilter()}
            class="shrink-0 rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface)] px-1.5 py-0.5 text-[11px] font-medium text-[var(--on-surface)] hover:border-[var(--accent)]"
          >
            {t('view.clearArtistFilter')}
          </button>
        </div>
      {/if}

      {#if authStore.hasBothProviders}
        <div class="flex items-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-0.5 text-[11px]" role="group" aria-label={t('view.filterProvider')}>
          {#each [
            { id: 'all', label: t('common.all') },
            { id: 'plex', label: 'Plex' },
            { id: 'jellyfin', label: 'Jellyfin' },
          ] as opt (opt.id)}
            <button
              type="button"
              aria-pressed={libraryStore.providerFilter === opt.id}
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

      <div class="hidden items-center gap-2 text-[11px] text-[var(--on-surface-muted)] sm:flex">
        <span class="limusc-kbd">j/k</span><span>{t('view.hintMove')}</span>
        <span class="limusc-kbd">d</span><span>{t('view.hintDownload')}</span>
        <span class="limusc-kbd">Enter</span><span>{t('view.hintOpen')}</span>
      </div>
    </div>
  </div>

  <div
    bind:this={scroller}
    onscroll={handleScroll}
    style:overflow-anchor="none"
    class="flex-1 overflow-y-auto px-5 py-4"
  >
    {#if showLoading}
      <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
        {#each Array(10) as _, i (i)}
          <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-2.5">
            <div class="aspect-square w-full rounded-[2px] bg-[var(--surface)]"></div>
            <div class="mt-2.5 h-3.5 w-3/4 rounded-[2px] bg-[var(--surface)]"></div>
            <div class="mt-1.5 h-3 w-1/2 rounded-[2px] bg-[var(--surface)]"></div>
          </div>
        {/each}
      </div>
    {:else if showError}
      <div role="alert" class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-16 text-center">
        <Icon name="alert-triangle" size={28} class="text-[var(--error)]" />
        <p class="mt-3 text-[13.5px] font-medium text-[var(--on-surface)]">{t('view.libraryLoadError')}</p>
        <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.albumsError}</p>
        <button
          type="button"
          onclick={retry}
          class="mt-4 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
        >
          {t('common.retry')}
        </button>
      </div>
    {:else if albums.length === 0}
      <div class="flex flex-col items-center justify-center rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-6 py-16 text-center">
        <Icon name="disc" size={28} class="text-[var(--outline)]" />
        <p class="mt-3 text-[13.5px] font-medium text-[var(--on-surface)]">{t('view.albumsEmptyTitle')}</p>
        <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">
          {t('view.emptyHint')}
        </p>
      </div>
    {:else}
      <div
        bind:this={gridEl}
        class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5"
        style:padding-top="{padTop}px"
        style:padding-bottom="{padBottom}px"
      >
        {#each visibleAlbums as album, i (album.ratingKey)}
          {@const coverUrl = coverFor(album)}
          <article
            onmouseenter={() => {
              if (!isScrolling) uiStore.cursorIndex = startIdx + i;
            }}
            class="limusc-draggable group relative flex flex-col rounded-[4px] border p-2.5 text-left transition-[border-color,background-color] duration-[80ms] {uiStore.cursorIndex === (startIdx + i)
              ? 'bg-[var(--surface)]'
              : 'border-[var(--outline-variant)] bg-[var(--surface-low)] hover:border-[var(--outline)] focus-within:border-[var(--outline)]'}"
            style:border-color={uiStore.cursorIndex === (startIdx + i) ? 'var(--accent)' : undefined}
          >
            <button
              type="button"
              aria-label={t('view.openAlbum', { title: album.title, artist: album.artistName })}
              onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'album', album })}
              onclick={() => {
                if (dragStore.consumeRecentDrag()) return;
                openAlbum(album, (startIdx + i));
              }}
              oncontextmenu={(e) => {
                e.preventDefault();
                uiStore.cursorIndex = (startIdx + i);
                uiStore.openActionMenu({ kind: 'album', album, x: e.clientX, y: e.clientY });
              }}
              class="flex flex-1 cursor-pointer flex-col text-left"
            >
              <div class="relative aspect-square w-full overflow-hidden rounded-[2px] bg-[var(--surface-high)] {album.thumbKey ? 'limusc-skeleton' : ''}">
                {#if coverUrl}
                  <img
                    use:coverImg
                    src={coverUrl}
                    alt={album.title}
                    width="240"
                    height="240"
                    loading="lazy"
                    decoding="async"
                    draggable="false"
                    class="limusc-cover-img h-full w-full object-cover"
                  />
                {:else if !album.thumbKey}
                  <div class="flex h-full w-full items-center justify-center bg-[var(--surface-high)] text-[var(--outline)]">
                    <Icon name="disc" size={32} />
                  </div>
                {/if}
              </div>

              <div class="mt-2.5 flex w-full min-w-0 flex-1 flex-col">
                <div class="h-[19px] truncate font-[var(--font-display)] text-[13.5px] leading-[19px] font-semibold text-[var(--on-surface)]">
                  {album.title}
                </div>
                <div class="h-[17px] truncate text-[12px] leading-[17px] text-[var(--on-surface-muted)]">
                  {album.artistName}
                </div>

                <div class="mt-2 flex h-[22px] items-center justify-between gap-2 whitespace-nowrap border-t border-[var(--outline-variant)]/70 pt-1.5 text-[10.5px] limusc-mono-nums">
                  <span class="flex shrink-0 items-center gap-1.5 text-[var(--on-surface-muted)]">
                    <span>{album.year ?? '—'}</span>
                    {#if authStore.hasBothProviders}
                      <span class="rounded-[2px] border border-[var(--outline-variant)] px-1 text-[9px] uppercase text-[var(--on-surface-muted)]">
                        {album.provider === 'jellyfin' ? 'JF' : 'PX'}
                      </span>
                    {/if}
                  </span>
                  {#if playingAlbumKey === album.ratingKey}
                    <span class="truncate font-semibold" style:color="var(--accent)">{t('view.playingBadge')}</span>
                  {:else if album.isDownloaded}
                    <span class="truncate text-[var(--secondary)]">{t('view.localBadge')}</span>
                  {:else}
                    <span class="truncate text-[var(--on-surface-muted)]">{formatBitDepthRate(album.codecSummary)}</span>
                  {/if}
                </div>
              </div>
            </button>

            <button
              type="button"
              data-no-drag
              onclick={(e) => handleDownloadToggle(e, album)}
              aria-label={album.isDownloaded ? t('view.removeDownload', { title: album.title }) : t('view.downloadTitle', { title: album.title })}
              title={album.isDownloaded ? t('view.downloadedTooltip') : t('view.downloadAlbumTooltip')}
              class="absolute top-4 right-4 z-10 flex min-h-6 min-w-6 items-center justify-center gap-1 rounded-[3px] border px-1.5 py-0.5 text-[10.5px] font-medium limusc-mono-nums transition-opacity {album.isDownloaded || album.downloadedCount > 0
                ? 'border-[var(--tertiary)] bg-[var(--tertiary)] text-[var(--tertiary-on)] opacity-100'
                : 'border-[var(--outline-variant)] bg-[var(--surface-dim)]/95 text-[var(--on-surface)] opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100'}"
            >
              <Icon name={album.isDownloaded ? 'check' : 'download'} size={10} />
              <span>d</span>
            </button>
          </article>
        {/each}
      </div>
    {/if}
  </div>
</section>

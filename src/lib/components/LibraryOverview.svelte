<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { dragStore } from '../stores/drag.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, ProviderFilter } from '../types';
  import { coverImg } from '../utils/coverImg';
  import { formatBitDepthRate, formatBytes, formatTimeMs } from '../utils/format';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte';

  interface Props {
    onRetry: () => void;
  }

  let { onRetry }: Props = $props();

  let featuredAlbums = $derived(libraryStore.albums.slice(0, 10));
  let featuredArtists = $derived(libraryStore.artists.slice(0, 8));
  let featuredPlaylists = $derived(libraryStore.playlists.slice(0, 6));
  let localAlbums = $derived(downloadsStore.albums.slice(0, 5));
  let playingAlbumKey = $derived(playbackStore.currentTrack?.albumRatingKey ?? null);

  let initialLoading = $derived(
    libraryStore.loading &&
      libraryStore.albums.length === 0 &&
      libraryStore.artists.length === 0 &&
      libraryStore.playlists.length === 0,
  );

  let initialError = $derived(
    Boolean(libraryStore.albumsError) &&
      libraryStore.albums.length === 0 &&
      libraryStore.artists.length === 0 &&
      libraryStore.playlists.length === 0,
  );

  let isAllEmpty = $derived(
    !initialLoading &&
      !initialError &&
      libraryStore.albums.length === 0 &&
      libraryStore.artists.length === 0 &&
      libraryStore.playlists.length === 0,
  );

  function coverFor(album: Album): string | null {
    return libraryStore.getCoverUrl(album.coverPath, album.thumbKey, 240);
  }

  function placeholderFor(album: Album): string | null {
    return album.coverPlaceholder ?? libraryStore.getCoverPlaceholder(album.thumbKey);
  }

  function placeholderStyle(album: Album): string | undefined {
    const uri = placeholderFor(album);
    return uri ? `url("${uri}")` : undefined;
  }

  function openAlbum(album: Album, idx: number) {
    uiStore.cursorIndex = idx;
    void libraryStore.openAlbum(album);
    uiStore.navigate('album-detail');
  }

  async function openArtist(album: Album) {
    const opened = await libraryStore.openArtistAlbums(album.artistRatingKey, album.artistName, album.provider);
    if (opened) {
      uiStore.navigate('albums');
    }
  }

  function openAllAlbums() {
    if (libraryStore.activeArtistFilter) {
      void libraryStore.clearArtistFilter();
    }
    uiStore.navigate('albums');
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
    <div class="flex flex-wrap items-baseline gap-3">
      <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
        {t('nav.library')}
      </h1>
      <span class="text-[12px] text-[var(--on-surface-muted)] limusc-mono-nums">
        {t('view.overviewSummary', {
          albums: t('common.albums', { count: libraryStore.albums.length }),
          artists: t('common.artists', { count: libraryStore.artists.length }),
          playlists: t('common.playlists', { count: libraryStore.playlists.length }),
          offline: t('common.offlineCount', { count: downloadsStore.albums.length }),
        })}
      </span>
    </div>

    <div class="flex flex-wrap items-center gap-2.5">
      {#if authStore.hasBothProviders}
        <div
          class="flex items-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-0.5 text-[11px]"
          role="group"
          aria-label={t('view.filterProvider')}
        >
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
    </div>
  </div>

  <div class="flex-1 overflow-y-auto px-5 py-5">
    {#if initialLoading}
      <div class="flex flex-col gap-6" aria-busy="true" aria-label={t('view.libraryLoading')}>
        <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
          {#each Array(5) as _, i (i)}
            <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-2.5">
              <div class="aspect-square w-full rounded-[2px] bg-[var(--surface)]"></div>
              <div class="mt-2.5 h-3.5 w-3/4 rounded-[2px] bg-[var(--surface)]"></div>
              <div class="mt-1.5 h-3 w-1/2 rounded-[2px] bg-[var(--surface)]"></div>
            </div>
          {/each}
        </div>
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <div class="h-36 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)]"></div>
          <div class="h-36 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)]"></div>
        </div>
      </div>
    {:else if initialError}
      <div
        role="alert"
        class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-16 text-center"
      >
        <Icon name="alert-triangle" size={28} class="text-[var(--error)]" />
        <p class="mt-3 text-[13.5px] font-medium text-[var(--on-surface)]">{t('view.libraryLoadError')}</p>
        <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.albumsError}</p>
        <button
          type="button"
          onclick={onRetry}
          class="mt-4 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
        >
          {t('common.retry')}
        </button>
      </div>
    {:else if isAllEmpty}
      <div class="flex flex-col items-center justify-center rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-6 py-16 text-center">
        <Icon name="disc" size={28} class="text-[var(--outline)]" />
        <p class="mt-3 text-[13.5px] font-medium text-[var(--on-surface)]">{t('view.libraryEmptyTitle')}</p>
        <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">
          {t('view.emptyHint')}
        </p>
      </div>
    {:else}
      <div class="flex flex-col gap-7">
        <!-- Álbumes destacados -->
        {#if featuredAlbums.length > 0 || libraryStore.albumsError}
          <section aria-labelledby="overview-albums-heading">
            <div class="mb-3 flex items-center justify-between gap-2">
              <h2
                id="overview-albums-heading"
                class="font-[var(--font-display)] text-[15px] font-semibold text-[var(--on-surface)]"
              >
                {t('nav.albums')}
              </h2>
              <button
                type="button"
                onclick={openAllAlbums}
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--on-surface-muted)] transition-colors hover:border-[var(--accent)] hover:text-[var(--on-surface)] limusc-mono-nums"
              >
                {t('view.viewAllCount', { count: libraryStore.albums.length })}
              </button>
            </div>

            {#if libraryStore.albumsError && featuredAlbums.length === 0}
              <div
                role="alert"
                class="flex items-center justify-between gap-3 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-4 py-3 text-[12px]"
              >
                <span class="truncate text-[var(--on-surface)]">{libraryStore.albumsError}</span>
                <button
                  type="button"
                  onclick={() => void libraryStore.loadAlbums()}
                  class="shrink-0 rounded-[4px] border border-[var(--error)] px-2.5 py-1 font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                >
                  {t('common.retry')}
                </button>
              </div>
            {:else}
              <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
                {#each featuredAlbums as album, idx (album.ratingKey)}
                  <article
                    data-cursor-active={uiStore.cursorIndex === idx ? 'true' : undefined}
                    onmouseenter={() => (uiStore.cursorIndex = idx)}
                    oncontextmenu={(e) => {
                      e.preventDefault();
                      uiStore.cursorIndex = idx;
                      uiStore.openActionMenu({ kind: 'album', album, x: e.clientX, y: e.clientY });
                    }}
                    class="limusc-draggable group relative flex flex-col rounded-[4px] border p-2.5 text-left transition-[border-color,background-color] duration-[80ms] {uiStore.cursorIndex === idx
                      ? 'bg-[var(--surface)]'
                      : 'border-[var(--outline-variant)] bg-[var(--surface-low)] hover:border-[var(--outline)] focus-within:border-[var(--outline)]'}"
                    style:border-color={uiStore.cursorIndex === idx ? 'var(--accent)' : undefined}
                  >
                    <button
                      type="button"
                      aria-label={t('view.openAlbum', { title: album.title, artist: album.artistName })}
                      onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'album', album })}
                      onclick={() => {
                        if (dragStore.consumeRecentDrag()) return;
                        openAlbum(album, idx);
                      }}
                      class="flex w-full cursor-pointer flex-col text-left"
                    >
                      <div
                        class="limusc-cover-box relative aspect-square w-full overflow-hidden rounded-[2px] bg-[var(--surface-high)]"
                        style:background-image={placeholderStyle(album)}
                      >
                        {#if album.thumbKey || album.coverPath}
                          <img
                            {@attach coverImg({
                              key: album.ratingKey,
                              src: coverFor(album),
                              paused: false,
                              hasThumb: Boolean(album.thumbKey),
                              hasPlaceholder: Boolean(placeholderFor(album)),
                            })}
                            alt={album.title}
                            width="240"
                            height="240"
                            loading="lazy"
                            decoding="async"
                            draggable="false"
                            class="limusc-cover-img h-full w-full object-cover"
                          />
                        {:else}
                          <div class="flex h-full w-full items-center justify-center bg-[var(--surface-high)] text-[var(--outline)]">
                            <Icon name="disc" size={32} />
                          </div>
                        {/if}
                      </div>

                      <div class="mt-2.5 w-full truncate font-[var(--font-display)] text-[13.5px] font-semibold text-[var(--on-surface)]">
                        {album.title}
                      </div>
                    </button>

                    <button
                      type="button"
                      data-no-drag
                      onclick={(e) => {
                        e.stopPropagation();
                        void openArtist(album);
                      }}
                      title={t('view.viewArtistAlbums', { artist: album.artistName })}
                      class="w-fit max-w-full cursor-pointer truncate text-left text-[12px] text-[var(--on-surface-muted)] transition-colors hover:text-[var(--accent)] hover:underline"
                    >
                      {album.artistName}
                    </button>

                    <div class="mt-2 flex items-center justify-between border-t border-[var(--outline-variant)]/70 pt-1.5 text-[10.5px] limusc-mono-nums">
                      <span class="flex items-center gap-1.5 text-[var(--on-surface-muted)]">
                        <span>{album.year ?? '—'}</span>
                        {#if authStore.hasBothProviders}
                          <span class="rounded-[2px] border border-[var(--outline-variant)] px-1 text-[9px] uppercase text-[var(--on-surface-muted)]">
                            {album.provider === 'jellyfin' ? 'JF' : 'PX'}
                          </span>
                        {/if}
                      </span>
                      {#if playingAlbumKey === album.ratingKey}
                        <span class="font-semibold" style:color="var(--accent)">{t('view.playingBadge')}</span>
                      {:else if album.isDownloaded}
                        <span class="text-[var(--secondary)]">{t('view.localBadge')}</span>
                      {:else}
                        <span class="text-[var(--on-surface-muted)]">{formatBitDepthRate(album.codecSummary)}</span>
                      {/if}
                    </div>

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
          </section>
        {/if}

        <!-- Descargados localmente (solo cuando no está activo Solo Offline) -->
        {#if !authStore.offlineOnly && localAlbums.length > 0}
          <section aria-labelledby="overview-local-heading">
            <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
              <div class="flex items-baseline gap-2.5">
                <h2
                  id="overview-local-heading"
                  class="font-[var(--font-display)] text-[15px] font-semibold text-[var(--on-surface)]"
                >
                  {t('view.downloadedLocally')}
                </h2>
                <span class="text-[11.5px] text-[var(--secondary)] limusc-mono-nums">
                  {t('common.tracks', { count: downloadsStore.diskUsage.trackCount })} · {formatBytes(downloadsStore.diskUsage.audioBytes)}
                </span>
              </div>
              <button
                type="button"
                onclick={() => uiStore.navigate('downloads')}
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--on-surface-muted)] transition-colors hover:border-[var(--secondary)] hover:text-[var(--on-surface)]"
              >
                {t('view.viewDownloads')}
              </button>
            </div>

            <div class="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-5">
              {#each localAlbums as album (album.ratingKey)}
                <button
                  type="button"
                  aria-label={t('view.openLocalAlbum', { title: album.title, artist: album.artistName })}
                  onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'album', album })}
                  onclick={() => {
                    if (dragStore.consumeRecentDrag()) return;
                    void libraryStore.openAlbum(album);
                    uiStore.navigate('album-detail');
                  }}
                  oncontextmenu={(e) => {
                    e.preventDefault();
                    uiStore.openActionMenu({ kind: 'album', album, x: e.clientX, y: e.clientY });
                  }}
                  class="limusc-draggable flex items-center gap-2.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-2 text-left transition-colors hover:border-[var(--secondary)]"
                >
                  <div
                    class="limusc-cover-box h-12 w-12 shrink-0 overflow-hidden rounded-[2px] bg-[var(--surface-high)]"
                    style:background-image={placeholderStyle(album)}
                  >
                    {#if album.thumbKey || album.coverPath}
                      <img
                        {@attach coverImg({
                          key: album.ratingKey,
                          src: coverFor(album),
                          paused: false,
                          hasThumb: Boolean(album.thumbKey),
                          hasPlaceholder: Boolean(placeholderFor(album)),
                        })}
                        alt={album.title}
                        width="180"
                        height="180"
                        loading="lazy"
                        decoding="async"
                        draggable="false"
                        class="limusc-cover-img h-full w-full object-cover"
                      />
                    {:else}
                      <div class="flex h-full w-full items-center justify-center bg-[var(--surface-high)] text-[var(--outline)]">
                        <Icon name="disc" size={18} />
                      </div>
                    {/if}
                  </div>
                  <div class="min-w-0 flex-1">
                    <div class="truncate text-[12.5px] font-semibold text-[var(--on-surface)]">
                      {album.title}
                    </div>
                    <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                      {album.artistName}
                    </div>
                    <div class="mt-0.5 text-[10px] text-[var(--secondary)] limusc-mono-nums">
                      {t('view.localAlbumTracks', { tracks: t('common.tracks', { count: album.downloadedCount }) })}
                    </div>
                  </div>
                </button>
              {/each}
            </div>
          </section>
        {/if}

        <!-- Artistas + Playlists -->
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <section aria-labelledby="overview-artists-heading">
            <div class="mb-3 flex items-center justify-between gap-2">
              <h2
                id="overview-artists-heading"
                class="font-[var(--font-display)] text-[15px] font-semibold text-[var(--on-surface)]"
              >
                {t('nav.artists')}
              </h2>
              <button
                type="button"
                onclick={() => uiStore.navigate('artists')}
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--on-surface-muted)] transition-colors hover:border-[var(--accent)] hover:text-[var(--on-surface)] limusc-mono-nums"
              >
                {t('view.viewAllCount', { count: libraryStore.artists.length })}
              </button>
            </div>

            {#if libraryStore.artistsError && featuredArtists.length === 0}
              <div
                role="alert"
                class="flex items-center justify-between gap-3 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-3.5 py-2.5 text-[12px]"
              >
                <span class="truncate text-[var(--on-surface)]">{libraryStore.artistsError}</span>
                <button
                  type="button"
                  onclick={() => void libraryStore.loadArtists()}
                  class="shrink-0 rounded-[4px] border border-[var(--error)] px-2.5 py-1 font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                >
                  {t('common.retry')}
                </button>
              </div>
            {:else if featuredArtists.length === 0}
              <p class="rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-4 py-6 text-center text-[12.5px] text-[var(--on-surface-muted)]">
                {t('artists.empty')}
              </p>
            {:else}
              <div class="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                {#each featuredArtists as artist (artist.ratingKey)}
                  <button
                    type="button"
                    onclick={() => {
                      void libraryStore.loadAlbums({ ratingKey: artist.ratingKey, title: artist.title });
                      uiStore.navigate('albums');
                    }}
                    class="flex items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-3 py-2 text-left transition-colors hover:border-[var(--accent)] hover:bg-[var(--surface)]"
                  >
                    <span class="truncate text-[12.5px] font-medium text-[var(--on-surface)]">
                      {artist.title}
                    </span>
                    <span class="flex shrink-0 items-center gap-1.5 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
                      {#if authStore.hasBothProviders}
                        <span class="rounded-[2px] border border-[var(--outline-variant)] px-1 text-[9px] uppercase">
                          {artist.provider === 'jellyfin' ? 'JF' : 'PX'}
                        </span>
                      {/if}
                      {artist.albumCount ?? '—'}
                    </span>
                  </button>
                {/each}
              </div>
            {/if}
          </section>

          <section aria-labelledby="overview-playlists-heading">
            <div class="mb-3 flex items-center justify-between gap-2">
              <h2
                id="overview-playlists-heading"
                class="font-[var(--font-display)] text-[15px] font-semibold text-[var(--on-surface)]"
              >
                {t('nav.playlists')}
              </h2>
              <button
                type="button"
                onclick={() => uiStore.navigate('playlists')}
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--on-surface-muted)] transition-colors hover:border-[var(--accent)] hover:text-[var(--on-surface)] limusc-mono-nums"
              >
                {t('view.viewAllCountFem', { count: libraryStore.playlists.length })}
              </button>
            </div>

            {#if libraryStore.playlistsError && featuredPlaylists.length === 0}
              <div
                role="alert"
                class="flex items-center justify-between gap-3 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-3.5 py-2.5 text-[12px]"
              >
                <span class="truncate text-[var(--on-surface)]">{libraryStore.playlistsError}</span>
                <button
                  type="button"
                  onclick={() => void libraryStore.loadPlaylists()}
                  class="shrink-0 rounded-[4px] border border-[var(--error)] px-2.5 py-1 font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                >
                  {t('common.retry')}
                </button>
              </div>
            {:else if featuredPlaylists.length === 0}
              <p class="rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-4 py-6 text-center text-[12.5px] text-[var(--on-surface-muted)]">
                {t('playlists.empty')}
              </p>
            {:else}
              <div class="flex flex-col gap-1.5">
                {#each featuredPlaylists as pl (pl.ratingKey)}
                  <button
                    type="button"
                    onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'playlist', playlist: pl })}
                    onclick={() => {
                      if (dragStore.consumeRecentDrag()) return;
                      void libraryStore.openPlaylist(pl);
                      uiStore.navigate('playlist-detail');
                    }}
                    oncontextmenu={(e) => {
                      e.preventDefault();
                      uiStore.openActionMenu({ kind: 'playlist', playlist: pl, x: e.clientX, y: e.clientY });
                    }}
                    class="limusc-draggable flex items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-3 py-2 text-left transition-colors hover:border-[var(--accent)] hover:bg-[var(--surface)]"
                  >
                    <span class="truncate text-[12.5px] font-medium text-[var(--on-surface)]">
                      {pl.title}
                    </span>
                    <span class="flex shrink-0 items-center gap-1.5 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
                      {#if authStore.hasBothProviders}
                        <span class="rounded-[2px] border border-[var(--outline-variant)] px-1 text-[9px] uppercase">
                          {pl.provider === 'jellyfin' ? 'JF' : 'PX'}
                        </span>
                      {/if}
                      {t('common.tracks', { count: pl.leafCount })} · {formatTimeMs(pl.durationMs)}
                    </span>
                  </button>
                {/each}
              </div>
            {/if}
          </section>
        </div>
      </div>
    {/if}
  </div>
</section>

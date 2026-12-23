<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from './lib/i18n/index.svelte';
  import { subscribeLimuscEvents } from './lib/api/events';
  import ActionMenu from './lib/components/ActionMenu.svelte';
  import AlbumDetail from './lib/components/AlbumDetail.svelte';
  import AuthScreen from './lib/components/AuthScreen.svelte';
  import CommandPalette from './lib/components/CommandPalette.svelte';
  import DragGhost from './lib/components/DragGhost.svelte';
  import Icon from './lib/components/Icon.svelte';
  import LibraryGrid from './lib/components/LibraryGrid.svelte';
  import LibraryOverview from './lib/components/LibraryOverview.svelte';
  import MiniPlayer from './lib/components/MiniPlayer.svelte';
  import PlayerBar from './lib/components/PlayerBar.svelte';
  import QueuePanel from './lib/components/QueuePanel.svelte';
  import SettingsView from './lib/components/SettingsView.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import TopBar from './lib/components/TopBar.svelte';
  import { authStore } from './lib/stores/auth.svelte';
  import { downloadsStore } from './lib/stores/downloads.svelte';
  import { dragStore } from './lib/stores/drag.svelte';
  import { libraryStore } from './lib/stores/library.svelte';
  import { playbackStore } from './lib/stores/playback.svelte';
  import { themeStore } from './lib/stores/theme.svelte';
  import { uiStore } from './lib/stores/ui.svelte';
  import { formatBytes, formatSpecsDetail, formatTimeMs } from './lib/utils/format';

  let showAuth = $derived(!authStore.offlineOnly && !authStore.hasAnyServer);
  let showPlayerBar = $derived(
    Boolean(playbackStore.currentTrack) && playbackStore.snapshot.status !== 'stopped',
  );
  let currentTrack = $derived(playbackStore.currentTrack);
  let currentCover = $derived(
    currentTrack ? libraryStore.getCoverUrl(currentTrack.coverPath, currentTrack.thumbKey, 400) : null,
  );

  // Chameleon color extraction whenever the active track's cover changes
  $effect(() => {
    const track = playbackStore.currentTrack;
    if (!track || themeStore.mode !== 'chameleon') return;
    const url = libraryStore.getCoverUrl(track.coverPath, track.thumbKey);
    if (url) {
      void themeStore.morphFromCover(url);
    }
  });

  async function refreshInitialData() {
    await Promise.allSettled([
      libraryStore.loadAlbums(),
      libraryStore.loadArtists(),
      libraryStore.loadPlaylists(),
      downloadsStore.refresh(),
    ]);
  }

  function handleWindowResize() {
    uiStore.autoCollapsedMini = window.innerWidth < 480;
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    const isTyping =
      target?.tagName === 'INPUT' ||
      target?.tagName === 'TEXTAREA' ||
      target?.isContentEditable;

    // Ctrl+K -> Command Palette
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (uiStore.commandPaletteOpen) uiStore.closePalette();
      else uiStore.openPalette();
      return;
    }

    // Ctrl+M -> Mini-Player toggle
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'm') {
      e.preventDefault();
      void uiStore.toggleMiniPlayer();
      return;
    }

    // Ctrl+, -> Settings toggle
    if ((e.ctrlKey || e.metaKey) && e.key === ',') {
      e.preventDefault();
      uiStore.navigate(uiStore.view === 'settings' ? uiStore.lastListView : 'settings');
      return;
    }

    if (uiStore.commandPaletteOpen || isTyping) return;

    if (e.key === '/') {
      e.preventDefault();
      uiStore.openPalette();
      return;
    }

    if (e.key === ' ') {
      e.preventDefault();
      void playbackStore.togglePause();
      return;
    }

    if (e.key === 'j') {
      e.preventDefault();
      const maxLen =
        uiStore.view === 'album-detail'
          ? libraryStore.selectedAlbumTracks.length
          : uiStore.view === 'downloads'
            ? downloadsStore.albums.length
            : uiStore.view === 'artists'
              ? libraryStore.artists.length
              : uiStore.view === 'playlists'
                ? libraryStore.playlists.length
                : uiStore.view === 'playlist-detail'
                  ? libraryStore.selectedPlaylistTracks.length
                  : uiStore.view === 'library'
                    ? Math.min(10, libraryStore.albums.length)
                    : libraryStore.albums.length;
      if (maxLen > 0) {
        uiStore.cursorIndex = Math.min(maxLen - 1, uiStore.cursorIndex + 1);
      }
      return;
    }

    if (e.key === 'k') {
      e.preventDefault();
      uiStore.cursorIndex = Math.max(0, uiStore.cursorIndex - 1);
      return;
    }

    if (e.key === 'Enter') {
      if (uiStore.view === 'library') {
        const album = libraryStore.albums.slice(0, 10)[uiStore.cursorIndex];
        if (album) {
          e.preventDefault();
          void libraryStore.openAlbum(album);
          uiStore.navigate('album-detail');
        }
      } else if (uiStore.view === 'albums') {
        const album = libraryStore.albums[uiStore.cursorIndex];
        if (album) {
          e.preventDefault();
          void libraryStore.openAlbum(album);
          uiStore.navigate('album-detail');
        }
      } else if (uiStore.view === 'downloads') {
        const album = downloadsStore.albums[uiStore.cursorIndex];
        if (album) {
          e.preventDefault();
          void libraryStore.openAlbum(album);
          uiStore.navigate('album-detail');
        }
      } else if (uiStore.view === 'artists') {
        const artist = libraryStore.artists[uiStore.cursorIndex];
        if (artist) {
          e.preventDefault();
          void libraryStore.loadAlbums({ ratingKey: artist.ratingKey, title: artist.title });
          uiStore.navigate('albums');
        }
      } else if (uiStore.view === 'playlists') {
        const pl = libraryStore.playlists[uiStore.cursorIndex];
        if (pl) {
          e.preventDefault();
          void libraryStore.openPlaylist(pl);
          uiStore.navigate('playlist-detail');
        }
      } else if (uiStore.view === 'album-detail') {
        const track = libraryStore.selectedAlbumTracks[uiStore.cursorIndex];
        if (track) {
          e.preventDefault();
          void playbackStore.playTrack(track, libraryStore.selectedAlbumTracks, uiStore.cursorIndex);
        }
      } else if (uiStore.view === 'playlist-detail') {
        const track = libraryStore.selectedPlaylistTracks[uiStore.cursorIndex];
        if (track) {
          e.preventDefault();
          void playbackStore.playTrack(track, libraryStore.selectedPlaylistTracks, uiStore.cursorIndex);
        }
      }
      return;
    }

    if (e.key === 'd') {
      if (uiStore.view === 'library' || uiStore.view === 'albums') {
        const list = uiStore.view === 'library' ? libraryStore.albums.slice(0, 10) : libraryStore.albums;
        const album = list[uiStore.cursorIndex];
        if (album) {
          e.preventDefault();
          if (album.isDownloaded) {
            void downloadsStore.removeAlbum(album.ratingKey).then(() => libraryStore.loadAlbums());
            uiStore.showToast(t('toast.removed', { title: album.title }));
          } else {
            void downloadsStore.downloadAlbum(album);
            uiStore.showToast(t('toast.downloadQueued', { title: album.title }));
          }
        }
      } else if (uiStore.view === 'album-detail') {
        const track = libraryStore.selectedAlbumTracks[uiStore.cursorIndex];
        if (track) {
          e.preventDefault();
          if (track.isLocal || downloadsStore.isLocalTrack(track.ratingKey)) {
            void downloadsStore.removeTrack(track.ratingKey);
            uiStore.showToast(t('toast.localCopyRemoved', { title: track.title }));
          } else {
            void downloadsStore.downloadTrack(track, libraryStore.selectedAlbum ?? undefined);
            uiStore.showToast(t('toast.downloading', { title: track.title }));
          }
        }
      }
      return;
    }

    if (e.key === 'Escape' && uiStore.view === 'album-detail') {
      uiStore.navigate(uiStore.lastListView);
    } else if (e.key === 'Escape' && uiStore.view === 'playlist-detail') {
      uiStore.navigate('playlists');
    }
  }

  function handleGlobalContextMenu(e: MouseEvent) {
    const target = e.target as HTMLElement | null;
    if (target?.closest('input, textarea, select, [contenteditable="true"], a')) return;
    if (!e.defaultPrevented) {
      uiStore.closeActionMenu();
    }
    e.preventDefault();
  }

  onMount(() => {
    themeStore.applyToRoot();
    uiStore.queueOpen = window.innerWidth >= 1024;
    handleWindowResize();
    window.addEventListener('resize', handleWindowResize);
    window.addEventListener('keydown', handleGlobalKeydown);
    window.addEventListener('contextmenu', handleGlobalContextMenu);

    let unlisten: (() => void) | undefined;

    (async () => {
      unlisten = await subscribeLimuscEvents({
        onPlaybackState: (s) => playbackStore.applyState(s),
        onPlaybackProgress: (p) => playbackStore.applyProgress(p),
        onTrackChanged: (ev) => playbackStore.applyTrackChanged(ev),
        onPlaybackError: (msg) => {
          playbackStore.setError(msg);
          uiStore.showToast(msg, 4500);
        },
        onDownloadProgress: (ev) => downloadsStore.applyProgress(ev),
        onConnectionStatus: (ev) => authStore.applyConnectionStatus(ev),
        onCoverPlaceholders: (batch) => libraryStore.applyPlaceholders(batch),
      });

      await authStore.loadSession();
      await playbackStore.sync();
      await downloadsStore.refresh();

      if (authStore.offlineOnly || authStore.hasAnyServer) {
        await refreshInitialData();
      }
    })();

    return () => {
      window.removeEventListener('resize', handleWindowResize);
      window.removeEventListener('keydown', handleGlobalKeydown);
      window.removeEventListener('contextmenu', handleGlobalContextMenu);
      unlisten?.();
    };
  });
</script>

{#if uiStore.isCompact}
  <MiniPlayer />
{:else if showAuth}
  <AuthScreen onReady={() => void refreshInitialData()} />
{:else}
  <div class="flex h-full flex-col overflow-hidden bg-[var(--bg)]">
    <TopBar />

    <div class="flex min-h-0 flex-1 overflow-hidden">
      <Sidebar />

      <main class="min-w-0 flex-1 overflow-hidden">
        {#if uiStore.view === 'library'}
          <LibraryOverview onRetry={() => void refreshInitialData()} />
        {:else if uiStore.view === 'albums'}
          <LibraryGrid albums={libraryStore.albums} heading={t('nav.albums')} retry={() => void refreshInitialData()} />
        {:else if uiStore.view === 'downloads'}
          <LibraryGrid
            albums={downloadsStore.albums}
            heading={t('view.downloadsHeading')}
            subtitle={t('view.downloadsSubtitle', {
              tracks: t('common.tracks', { count: downloadsStore.diskUsage.trackCount }),
              size: formatBytes(downloadsStore.diskUsage.audioBytes),
            })}
          />
        {:else if uiStore.view === 'album-detail' && libraryStore.selectedAlbum}
          <AlbumDetail album={libraryStore.selectedAlbum} tracks={libraryStore.selectedAlbumTracks} />
        {:else if uiStore.view === 'artists'}
          <section class="flex h-full flex-col overflow-hidden">
            <div class="border-b border-[var(--outline-variant)] px-5 py-3.5">
              <h1 class="font-[var(--font-display)] text-[22px] font-bold text-[var(--on-surface)]">
                {t('nav.artists')}
              </h1>
            </div>
            <div class="flex-1 overflow-y-auto p-5">
              {#if libraryStore.artistsLoading && libraryStore.artists.length === 0}
                <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true" aria-label={t('artists.loading')}>
                  {#each Array(9) as _, i (i)}
                    <div class="h-10 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)]"></div>
                  {/each}
                </div>
              {:else if libraryStore.artistsError && libraryStore.artists.length === 0}
                <div role="alert" class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-14 text-center">
                  <Icon name="alert-triangle" size={26} class="text-[var(--error)]" />
                  <p class="mt-2.5 text-[13.5px] font-medium text-[var(--on-surface)]">{t('artists.loadError')}</p>
                  <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.artistsError}</p>
                  <button
                    type="button"
                    onclick={() => void libraryStore.loadArtists()}
                    class="mt-3.5 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                  >
                    {t('common.retry')}
                  </button>
                </div>
              {:else if libraryStore.artists.length === 0}
                <p class="text-[13px] text-[var(--on-surface-muted)]">
                  {t('artists.empty')}
                </p>
              {:else}
                <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
                  {#each libraryStore.artists as artist, idx (artist.ratingKey)}
                    <button
                      type="button"
                      onmouseenter={() => (uiStore.cursorIndex = idx)}
                      onclick={() => {
                        uiStore.cursorIndex = idx;
                        void libraryStore.loadAlbums({ ratingKey: artist.ratingKey, title: artist.title });
                        uiStore.navigate('albums');
                      }}
                      class="flex items-center justify-between rounded-[4px] border px-3 py-2.5 text-left transition-colors {uiStore.cursorIndex === idx
                        ? 'border-[var(--accent)] bg-[var(--surface)]'
                        : 'border-[var(--outline-variant)] bg-[var(--surface-low)] hover:border-[var(--accent)]'}"
                    >
                      <span class="truncate text-[13px] font-medium text-[var(--on-surface)]">
                        {artist.title}
                      </span>
                      <span class="flex items-center gap-1.5 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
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
            </div>
          </section>
        {:else if uiStore.view === 'playlists'}
          <section class="flex h-full flex-col overflow-hidden">
            <div class="border-b border-[var(--outline-variant)] px-5 py-3.5">
              <h1 class="font-[var(--font-display)] text-[22px] font-bold text-[var(--on-surface)]">
                {t('nav.playlists')}
              </h1>
            </div>
            <div class="flex-1 overflow-y-auto p-5">
              {#if libraryStore.playlistsLoading && libraryStore.playlists.length === 0}
                <div class="flex flex-col gap-1.5" aria-busy="true" aria-label={t('playlists.loading')}>
                  {#each Array(6) as _, i (i)}
                    <div class="h-11 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)]"></div>
                  {/each}
                </div>
              {:else if libraryStore.playlistsError && libraryStore.playlists.length === 0}
                <div role="alert" class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-14 text-center">
                  <Icon name="alert-triangle" size={26} class="text-[var(--error)]" />
                  <p class="mt-2.5 text-[13.5px] font-medium text-[var(--on-surface)]">{t('playlists.loadError')}</p>
                  <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.playlistsError}</p>
                  <button
                    type="button"
                    onclick={() => void libraryStore.loadPlaylists()}
                    class="mt-3.5 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                  >
                    {t('common.retry')}
                  </button>
                </div>
              {:else if libraryStore.playlists.length === 0}
                <p class="text-[13px] text-[var(--on-surface-muted)]">
                  {t('playlists.empty')}
                </p>
              {:else}
                <div class="flex flex-col gap-1.5">
                  {#each libraryStore.playlists as pl, idx (pl.ratingKey)}
                    <button
                      type="button"
                      onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'playlist', playlist: pl })}
                      onmouseenter={() => (uiStore.cursorIndex = idx)}
                      onclick={() => {
                        if (dragStore.consumeRecentDrag()) return;
                        uiStore.cursorIndex = idx;
                        void libraryStore.openPlaylist(pl);
                        uiStore.navigate('playlist-detail');
                      }}
                      oncontextmenu={(e) => {
                        e.preventDefault();
                        uiStore.cursorIndex = idx;
                        uiStore.openActionMenu({ kind: 'playlist', playlist: pl, x: e.clientX, y: e.clientY });
                      }}
                      class="limusc-draggable flex items-center justify-between rounded-[4px] border px-3.5 py-2.5 text-left transition-colors {uiStore.cursorIndex === idx
                        ? 'border-[var(--accent)] bg-[var(--surface)]'
                        : 'border-[var(--outline-variant)] bg-[var(--surface-low)] hover:border-[var(--accent)]'}"
                    >
                      <span class="font-medium text-[var(--on-surface)]">{pl.title}</span>
                      <span class="flex items-center gap-1.5 text-[11.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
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
            </div>
          </section>
        {:else if uiStore.view === 'playlist-detail' && libraryStore.selectedPlaylist}
          <section class="flex h-full flex-col overflow-hidden">
            <div class="flex items-center justify-between border-b border-[var(--outline-variant)] px-5 py-3.5">
              <div class="flex items-center gap-3">
                <button
                  type="button"
                  aria-label={t('nav.backToPlaylists')}
                  title={t('nav.backToPlaylists')}
                  onclick={() => uiStore.navigate('playlists')}
                  class="flex h-7 w-7 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] text-[var(--on-surface-muted)] hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
                >
                  <Icon name="arrow-left" size={14} />
                </button>
                <h1 class="font-[var(--font-display)] text-[20px] font-bold text-[var(--on-surface)]">
                  {libraryStore.selectedPlaylist.title}
                </h1>
              </div>
              <button
                type="button"
                onclick={() => {
                  const first = libraryStore.selectedPlaylistTracks[0];
                  if (first) void playbackStore.playTrack(first, libraryStore.selectedPlaylistTracks, 0);
                }}
                class="flex items-center gap-2 rounded-[4px] px-3 py-1.5 text-[12px] font-semibold"
                style:background-color="var(--accent)"
                style:color="var(--accent-on)"
              >
                <Icon name="play" size={12} /> {t('common.play')}
              </button>
            </div>
            <div class="flex-1 overflow-y-auto p-4">
              {#if libraryStore.playlistTracksLoading && libraryStore.selectedPlaylistTracks.length === 0}
                <div class="flex flex-col gap-1.5" aria-busy="true" aria-label={t('playlists.tracksLoading')}>
                  {#each Array(6) as _, i (i)}
                    <div class="h-11 rounded-[3px] border border-[var(--outline-variant)]/50 bg-[var(--surface-low)]"></div>
                  {/each}
                </div>
              {:else if libraryStore.playlistTracksError && libraryStore.selectedPlaylistTracks.length === 0}
                <div role="alert" class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-12 text-center">
                  <Icon name="alert-triangle" size={24} class="text-[var(--error)]" />
                  <p class="mt-2.5 text-[13px] font-medium text-[var(--on-surface)]">{t('playlists.tracksLoadError')}</p>
                  <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.playlistTracksError}</p>
                  <button
                    type="button"
                    onclick={() => libraryStore.selectedPlaylist && void libraryStore.openPlaylist(libraryStore.selectedPlaylist)}
                    class="mt-3 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
                  >
                    {t('common.retry')}
                  </button>
                </div>
              {:else if libraryStore.selectedPlaylistTracks.length === 0}
                <p class="px-2 py-8 text-center text-[13px] text-[var(--on-surface-muted)]">
                  {t('playlists.emptyPlaylist')}
                </p>
              {:else}
                {#each libraryStore.selectedPlaylistTracks as track, idx (track.ratingKey + '-' + idx)}
                  <button
                    type="button"
                    onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'track', track })}
                    onmouseenter={() => (uiStore.cursorIndex = idx)}
                    onclick={() => {
                      if (dragStore.consumeRecentDrag()) return;
                      uiStore.cursorIndex = idx;
                      void playbackStore.playTrack(track, libraryStore.selectedPlaylistTracks, idx);
                    }}
                    oncontextmenu={(e) => {
                      e.preventDefault();
                      uiStore.cursorIndex = idx;
                      uiStore.openActionMenu({
                        kind: 'track',
                        track,
                        queue: libraryStore.selectedPlaylistTracks,
                        startIndex: idx,
                        x: e.clientX,
                        y: e.clientY,
                      });
                    }}
                    class="limusc-draggable flex w-full items-center justify-between border-b border-[var(--outline-variant)]/50 px-2 py-2 text-left transition-colors {uiStore.cursorIndex === idx
                      ? 'bg-[var(--surface)]'
                      : 'hover:bg-[var(--surface-low)]'}"
                  >
                    <div class="min-w-0">
                      <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{track.title}</div>
                      <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                        {track.artistName} · {track.albumTitle}
                      </div>
                    </div>
                    <span class="shrink-0 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
                      {formatTimeMs(track.durationMs)}
                    </span>
                  </button>
                {/each}
              {/if}
            </div>
          </section>
        {:else if uiStore.view === 'now-playing'}
          <section
            class="flex h-full flex-col items-center justify-center p-8 text-center limusc-morph"
            style:background="var(--bg-tint)"
          >
            {#if currentTrack}
              <div class="h-64 w-64 overflow-hidden rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
                {#if currentCover}
                  <img src={currentCover} alt={currentTrack.albumTitle} width="256" height="256" class="h-full w-full object-cover" />
                {:else}
                  <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
                    <Icon name="disc" size={56} />
                  </div>
                {/if}
              </div>
              <h1 class="mt-5 font-[var(--font-display)] text-[26px] font-bold text-[var(--on-surface)]">
                {currentTrack.title}
              </h1>
              <div class="mt-1 text-[14px] text-[var(--on-surface-muted)]">
                {currentTrack.artistName} · {currentTrack.albumTitle}
              </div>
              <div class="mt-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1 text-[11.5px] limusc-mono-nums" style:color="var(--accent)">
                {formatSpecsDetail(currentTrack.specs)} · {playbackStore.snapshot.currentSource === 'local' ? t('common.localFile') : t('common.directPlay')} · Gapless
              </div>
            {:else}
              <Icon name="disc" size={44} class="text-[var(--outline)]" />
              <p class="mt-3 text-[14px] text-[var(--on-surface-muted)]">
                {@html t('nowPlaying.empty', { shortcut: '<span class="limusc-kbd">Ctrl+K</span>' })}
              </p>
            {/if}
          </section>
        {:else if uiStore.view === 'settings'}
          <SettingsView />
        {/if}
      </main>

      <QueuePanel />
    </div>

    {#if showPlayerBar}
      <PlayerBar />
    {/if}
  </div>
{/if}

<CommandPalette />
<ActionMenu />
<DragGhost />

{#if uiStore.toast}
  <div
    role="status"
    class="fixed right-4 z-50 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)] px-3 py-2 text-[12px] text-[var(--on-surface)] {showPlayerBar ? 'bottom-20' : 'bottom-4'}"
  >
    {uiStore.toast}
  </div>
{/if}

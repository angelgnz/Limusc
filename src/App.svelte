<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { t } from './lib/i18n/index.svelte';
  import { subscribeLimuscEvents } from './lib/api/events';
  import ActionMenu from './lib/components/ActionMenu.svelte';
  import AlbumDetail from './lib/components/AlbumDetail.svelte';
  import AuthScreen from './lib/components/AuthScreen.svelte';
  import CassetteDeck from './lib/components/CassetteDeck.svelte';
  import CommandPalette from './lib/components/CommandPalette.svelte';
  import DragGhost from './lib/components/DragGhost.svelte';
  import Icon from './lib/components/Icon.svelte';
  import LibraryGrid from './lib/components/LibraryGrid.svelte';
  import LibraryOverview from './lib/components/LibraryOverview.svelte';
  import MiniPlayer from './lib/components/MiniPlayer.svelte';
  import PlayerBar from './lib/components/PlayerBar.svelte';
  import QueuePanel from './lib/components/QueuePanel.svelte';
  import SettingsView from './lib/components/SettingsView.svelte';
  import ShortcutsModal from './lib/components/ShortcutsModal.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import SpinningDisc from './lib/components/SpinningDisc.svelte';
  import TopBar from './lib/components/TopBar.svelte';
  import { authStore } from './lib/stores/auth.svelte';
  import { downloadsStore } from './lib/stores/downloads.svelte';
  import { dragStore } from './lib/stores/drag.svelte';
  import { libraryStore } from './lib/stores/library.svelte';
  import { playbackStore } from './lib/stores/playback.svelte';
  import { themeStore } from './lib/stores/theme.svelte';
  import { uiStore } from './lib/stores/ui.svelte';
  import { formatBytes, formatSpecsDetail, formatSpecsShort, formatTimeMs } from './lib/utils/format';

  let showAuth = $derived(!authStore.offlineOnly && !authStore.hasAnyServer);
  let showPlayerBar = $derived(
    Boolean(playbackStore.currentTrack) && playbackStore.snapshot.status !== 'stopped',
  );
  let currentTrack = $derived(playbackStore.currentTrack);
  let currentCover = $derived(
    currentTrack ? libraryStore.getCoverUrl(currentTrack.coverPath, currentTrack.thumbKey, 400) : null,
  );
  let currentTrackAlbum = $derived(
    currentTrack ? libraryStore.resolveAlbumForTrack(currentTrack, downloadsStore.albums) : null,
  );

  function openCurrentTrackAlbum() {
    if (!currentTrackAlbum) return;
    void libraryStore.openAlbum(currentTrackAlbum);
    uiStore.navigate('album-detail');
  }

  async function openCurrentTrackArtist() {
    if (!currentTrack) return;
    const opened = await libraryStore.openArtistAlbums(
      currentTrack.artistRatingKey ?? currentTrackAlbum?.artistRatingKey,
      currentTrack.artistName,
      currentTrack.provider,
    );
    if (opened) {
      uiStore.navigate('albums');
    }
  }

  // Chameleon color extraction whenever the active track's cover changes
  $effect(() => {
    const track = playbackStore.currentTrack;
    if (!track || themeStore.mode !== 'chameleon') return;
    const url = libraryStore.getCoverUrl(track.coverPath, track.thumbKey);
    if (url) {
      void themeStore.morphFromCover(url);
    }
  });

  let lastKeyboardSeq = uiStore.cursorKeyboardSeq;
  $effect(() => {
    const seq = uiStore.cursorKeyboardSeq;
    if (seq === lastKeyboardSeq) return;
    lastKeyboardSeq = seq;
    untrack(() => {
      if (
        uiStore.view !== 'library' &&
        uiStore.view !== 'album-detail' &&
        uiStore.view !== 'artists' &&
        uiStore.view !== 'playlists' &&
        uiStore.view !== 'playlist-detail'
      ) {
        return;
      }
      queueMicrotask(() => {
        const el = document.querySelector<HTMLElement>('[data-cursor-active="true"]');
        el?.scrollIntoView({ block: 'nearest' });
      });
    });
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

  let pendingG = false;
  let pendingGTimer: ReturnType<typeof setTimeout> | null = null;

  function clearPendingG() {
    pendingG = false;
    if (pendingGTimer) {
      clearTimeout(pendingGTimer);
      pendingGTimer = null;
    }
  }

  function navigateMenu(view: 'library' | 'albums' | 'artists' | 'playlists' | 'downloads' | 'now-playing' | 'settings') {
    if ((view === 'library' || view === 'albums') && libraryStore.activeArtistFilter) {
      void libraryStore.clearArtistFilter();
    }
    uiStore.navigate(view);
  }

  function gridColumnsForView(view: string): number {
    if (view === 'albums' || view === 'downloads' || view === 'library') {
      return window.innerWidth >= 1280 ? 5 : window.innerWidth >= 768 ? 4 : window.innerWidth >= 640 ? 3 : 2;
    }
    if (view === 'artists') {
      return window.innerWidth >= 1024 ? 3 : window.innerWidth >= 640 ? 2 : 1;
    }
    return 1;
  }

  function maxItemsForView(view: string): number {
    if (view === 'album-detail') return libraryStore.selectedAlbumTracks.length;
    if (view === 'downloads') return downloadsStore.albums.length;
    if (view === 'artists') return libraryStore.artists.length;
    if (view === 'playlists') return libraryStore.playlists.length;
    if (view === 'playlist-detail') return libraryStore.selectedPlaylistTracks.length;
    if (view === 'library') return Math.min(10, libraryStore.albums.length);
    if (view === 'albums') return libraryStore.albums.length;
    return 0;
  }

  function openSelectedContextMenu() {
    const activeEl = document.querySelector<HTMLElement>('[data-cursor-active="true"]');
    const rect = activeEl?.getBoundingClientRect();
    const x = rect ? rect.left + Math.min(48, rect.width / 2) : window.innerWidth / 2;
    const y = rect ? rect.top + Math.min(48, rect.height / 2) : window.innerHeight / 2;

    if (uiStore.view === 'library') {
      const album = libraryStore.albums.slice(0, 10)[uiStore.cursorIndex];
      if (album) uiStore.openActionMenu({ kind: 'album', album, x, y });
    } else if (uiStore.view === 'albums') {
      const album = libraryStore.albums[uiStore.cursorIndex];
      if (album) uiStore.openActionMenu({ kind: 'album', album, x, y });
    } else if (uiStore.view === 'downloads') {
      const album = downloadsStore.albums[uiStore.cursorIndex];
      if (album) uiStore.openActionMenu({ kind: 'album', album, x, y });
    } else if (uiStore.view === 'playlists') {
      const playlist = libraryStore.playlists[uiStore.cursorIndex];
      if (playlist) uiStore.openActionMenu({ kind: 'playlist', playlist, x, y });
    } else if (uiStore.view === 'album-detail') {
      const track = libraryStore.selectedAlbumTracks[uiStore.cursorIndex];
      if (track) {
        uiStore.openActionMenu({
          kind: 'track',
          track,
          album: libraryStore.selectedAlbum ?? undefined,
          queue: libraryStore.selectedAlbumTracks,
          startIndex: uiStore.cursorIndex,
          x,
          y,
        });
      }
    } else if (uiStore.view === 'playlist-detail') {
      const track = libraryStore.selectedPlaylistTracks[uiStore.cursorIndex];
      if (track) {
        uiStore.openActionMenu({
          kind: 'track',
          track,
          queue: libraryStore.selectedPlaylistTracks,
          startIndex: uiStore.cursorIndex,
          x,
          y,
        });
      }
    }
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    // Hardware media keys (when the WebView has focus; MPRIS2 covers the rest)
    switch (e.key) {
      case 'MediaPlayPause':
        e.preventDefault();
        void playbackStore.togglePause();
        return;
      case 'MediaPlay':
        e.preventDefault();
        void playbackStore.play();
        return;
      case 'MediaPause':
        e.preventDefault();
        void playbackStore.pause();
        return;
      case 'MediaTrackNext':
        e.preventDefault();
        void playbackStore.next();
        return;
      case 'MediaTrackPrevious':
        e.preventDefault();
        void playbackStore.prev();
        return;
      case 'MediaStop':
        e.preventDefault();
        void playbackStore.stop();
        return;
    }

    const target = e.target as HTMLElement | null;
    const isTyping =
      target?.tagName === 'INPUT' ||
      target?.tagName === 'TEXTAREA' ||
      target?.tagName === 'SELECT' ||
      target?.isContentEditable;

    // Ctrl+K -> Command Palette
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      clearPendingG();
      if (uiStore.commandPaletteOpen) uiStore.closePalette();
      else uiStore.openPalette();
      return;
    }

    // Ctrl+M -> Mini-Player toggle
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'm') {
      e.preventDefault();
      clearPendingG();
      void uiStore.toggleMiniPlayer();
      return;
    }

    // Ctrl+, -> Settings toggle
    if ((e.ctrlKey || e.metaKey) && e.key === ',') {
      e.preventDefault();
      clearPendingG();
      uiStore.navigate(uiStore.view === 'settings' ? uiStore.lastListView : 'settings');
      return;
    }

    if (uiStore.shortcutsOpen) {
      if (e.key === 'Escape' || (e.key === '?' && !e.ctrlKey && !e.metaKey && !e.altKey)) {
        e.preventDefault();
        uiStore.closeShortcuts();
      }
      return;
    }

    if (e.key === 'Escape' && uiStore.commandPaletteOpen) {
      e.preventDefault();
      uiStore.closePalette();
      return;
    }

    if (uiStore.commandPaletteOpen || uiStore.actionMenu) return;

    if (e.key === 'Escape' && isTyping) {
      target?.blur();
      return;
    }

    if (isTyping || e.ctrlKey || e.metaKey || e.altKey) return;

    if (e.key === '?') {
      e.preventDefault();
      clearPendingG();
      uiStore.toggleShortcuts();
      return;
    }

    // Handle `g <key>` navigation chords
    if (pendingG) {
      clearPendingG();
      const k = e.key.toLowerCase();
      if (k === 'g') {
        e.preventDefault();
        if (uiStore.view === 'settings') {
          document.querySelector('main section')?.scrollTo({ top: 0 });
        } else {
          uiStore.setCursorFromKeyboard(0);
        }
        return;
      }
      if (k === 'l') {
        e.preventDefault();
        navigateMenu('library');
        return;
      }
      if (k === 'a') {
        e.preventDefault();
        navigateMenu('albums');
        return;
      }
      if (k === 'r') {
        e.preventDefault();
        navigateMenu('artists');
        return;
      }
      if (k === 'p') {
        e.preventDefault();
        navigateMenu('playlists');
        return;
      }
      if (k === 'd') {
        e.preventDefault();
        navigateMenu('downloads');
        return;
      }
      if (k === 'n') {
        e.preventDefault();
        navigateMenu('now-playing');
        return;
      }
      if (k === 's') {
        e.preventDefault();
        navigateMenu('settings');
        return;
      }
    }

    if (e.key === 'g') {
      pendingG = true;
      pendingGTimer = setTimeout(clearPendingG, 900);
      return;
    }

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

    // Direct menu & panel shortcuts
    if (e.key === '1') {
      e.preventDefault();
      navigateMenu('library');
      return;
    }
    if (e.key === '2') {
      e.preventDefault();
      navigateMenu('albums');
      return;
    }
    if (e.key === '3') {
      e.preventDefault();
      navigateMenu('artists');
      return;
    }
    if (e.key === '4') {
      e.preventDefault();
      navigateMenu('playlists');
      return;
    }
    if (e.key === '5') {
      e.preventDefault();
      navigateMenu('downloads');
      return;
    }
    if (e.key === '0') {
      e.preventDefault();
      navigateMenu('now-playing');
      return;
    }
    if (e.key === 'q') {
      e.preventDefault();
      uiStore.queueOpen = !uiStore.queueOpen;
      return;
    }
    if (e.key === 'o') {
      e.preventDefault();
      void authStore.toggleOfflineOnly().then(() => libraryStore.loadAlbums());
      return;
    }
    if (e.key === 'n') {
      e.preventDefault();
      void playbackStore.next();
      return;
    }
    if (e.key === 'p') {
      e.preventDefault();
      void playbackStore.prev();
      return;
    }
    if (e.key === 'm') {
      e.preventDefault();
      openSelectedContextMenu();
      return;
    }

    // Back / close detail or settings
    if (e.key === 'Escape' || e.key === 'Backspace') {
      if (uiStore.view === 'album-detail' || uiStore.view === 'settings') {
        e.preventDefault();
        uiStore.navigate(uiStore.lastListView);
      } else if (uiStore.view === 'playlist-detail') {
        e.preventDefault();
        uiStore.navigate('playlists');
      }
      return;
    }

    // Settings view owns its own hjkl / arrow navigation
    if (uiStore.view === 'settings') return;

    const maxLen = maxItemsForView(uiStore.view);
    const cols = gridColumnsForView(uiStore.view);

    if (e.key === 'j' || e.key === 'ArrowDown') {
      if (maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(Math.min(maxLen - 1, uiStore.cursorIndex + cols));
      }
      return;
    }

    if (e.key === 'k' || e.key === 'ArrowUp') {
      if (maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(Math.max(0, uiStore.cursorIndex - cols));
      }
      return;
    }

    if (e.key === 'l' || e.key === 'ArrowRight') {
      if (cols > 1 && maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(Math.min(maxLen - 1, uiStore.cursorIndex + 1));
      } else if (uiStore.view === 'playlists') {
        const pl = libraryStore.playlists[uiStore.cursorIndex];
        if (pl) {
          e.preventDefault();
          void libraryStore.openPlaylist(pl);
          uiStore.navigate('playlist-detail');
        }
      }
      return;
    }

    if (e.key === 'h' || e.key === 'ArrowLeft') {
      if (cols > 1 && maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(Math.max(0, uiStore.cursorIndex - 1));
      } else if (uiStore.view === 'album-detail') {
        e.preventDefault();
        uiStore.navigate(uiStore.lastListView);
      } else if (uiStore.view === 'playlist-detail') {
        e.preventDefault();
        uiStore.navigate('playlists');
      }
      return;
    }

    if (e.key === 'Home') {
      if (maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(0);
      }
      return;
    }

    if (e.key === 'End' || e.key === 'G') {
      if (maxLen > 0) {
        e.preventDefault();
        uiStore.setCursorFromKeyboard(maxLen - 1);
      }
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
      await uiStore.loadCloseToTray();
      await playbackStore.sync();
      await downloadsStore.refresh();

      if (authStore.offlineOnly || authStore.hasAnyServer) {
        await refreshInitialData();
      }
    })();

    return () => {
      clearPendingG();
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
                      data-cursor-active={uiStore.cursorIndex === idx ? 'true' : undefined}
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
                      data-cursor-active={uiStore.cursorIndex === idx ? 'true' : undefined}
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
                    data-cursor-active={uiStore.cursorIndex === idx ? 'true' : undefined}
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
            class="flex h-full flex-col items-center justify-center overflow-y-auto p-8 text-center limusc-morph"
            style:background="var(--bg-tint)"
          >
            {#if currentTrack}
              {#if uiStore.nowPlayingStyle === 'disc'}
                <button
                  type="button"
                  onclick={() => void playbackStore.togglePause()}
                  aria-label={playbackStore.snapshot.status === 'playing' ? t('player.pause') : t('player.play')}
                  class="cursor-pointer rounded-full transition-transform duration-150 active:scale-[0.985]"
                >
                  <SpinningDisc
                    coverUrl={currentCover}
                    artist={currentTrack.artistName}
                    album={currentTrack.albumTitle}
                    title={currentTrack.title}
                    paused={playbackStore.snapshot.status !== 'playing'}
                    size={288}
                  />
                </button>
              {:else if uiStore.nowPlayingStyle === 'cassette'}
                <button
                  type="button"
                  onclick={() => void playbackStore.togglePause()}
                  aria-label={playbackStore.snapshot.status === 'playing' ? t('player.pause') : t('player.play')}
                  class="cursor-pointer rounded-[18px] transition-transform duration-150 active:scale-[0.99]"
                >
                  <CassetteDeck
                    coverUrl={currentCover}
                    title={currentTrack.title}
                    artist={currentTrack.artistName}
                    album={currentTrack.albumTitle}
                    specsLabel={`${formatSpecsShort(currentTrack.specs)} · GAPLESS`}
                    trackIndex={currentTrack.trackIndex}
                    discIndex={currentTrack.discIndex}
                    progressPercent={playbackStore.progressPercent}
                    paused={playbackStore.snapshot.status !== 'playing'}
                  />
                </button>
              {:else}
                <div class="h-64 w-64 overflow-hidden rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
                  {#if currentCover}
                    <img src={currentCover} alt={currentTrack.albumTitle} width="256" height="256" class="h-full w-full object-cover" />
                  {:else}
                    <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
                      <Icon name="disc" size={56} />
                    </div>
                  {/if}
                </div>
              {/if}
              <h1 class="mt-5 font-[var(--font-display)] text-[26px] font-bold text-[var(--on-surface)]">
                {currentTrack.title}
              </h1>
              <div class="mt-1 flex flex-wrap items-center justify-center gap-1.5 text-[14px] text-[var(--on-surface-muted)]">
                <button
                  type="button"
                  onclick={() => void openCurrentTrackArtist()}
                  title={t('view.viewArtistAlbums', { artist: currentTrack.artistName })}
                  class="cursor-pointer transition-colors hover:text-[var(--accent)] hover:underline"
                >
                  {currentTrack.artistName}
                </button>
                <span aria-hidden="true">·</span>
                {#if currentTrackAlbum}
                  <button
                    type="button"
                    onclick={openCurrentTrackAlbum}
                    title={t('nowPlaying.goToAlbum')}
                    class="cursor-pointer transition-colors hover:text-[var(--accent)] hover:underline"
                  >
                    {currentTrack.albumTitle}
                  </button>
                {:else}
                  <span>{currentTrack.albumTitle}</span>
                {/if}
              </div>
              <div class="mt-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1 text-[11.5px] limusc-mono-nums" style:color="var(--accent)">
                {formatSpecsDetail(currentTrack.specs)} · {playbackStore.snapshot.currentSource === 'local' ? t('common.localFile') : t('common.directPlay')} · Gapless
              </div>
              {#if currentTrackAlbum}
                <button
                  type="button"
                  onclick={openCurrentTrackAlbum}
                  class="mt-4 flex cursor-pointer items-center gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3.5 py-1.5 text-[12px] font-medium text-[var(--on-surface)] transition-colors hover:border-[var(--accent)] hover:text-[var(--accent)]"
                >
                  <Icon name="disc" size={14} />
                  <span>{t('nowPlaying.goToAlbum')}</span>
                </button>
              {/if}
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
<ShortcutsModal />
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

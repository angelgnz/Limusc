<script lang="ts">
  import { t as tr } from '../i18n/index.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import Icon from './Icon.svelte';

  interface MenuItem {
    id: string;
    label: string;
    icon: 'disc' | 'play' | 'list-plus' | 'list-end' | 'download' | 'trash' | 'list-music';
    tone?: 'default' | 'accent' | 'danger';
    action: () => void;
  }

  let menuEl: HTMLDivElement | undefined = $state();
  let focusedIdx = $state(0);

  let target = $derived(uiStore.actionMenu);

  let title = $derived.by(() => {
    const t = target;
    if (!t) return '';
    if (t.kind === 'album') return t.album.title;
    if (t.kind === 'playlist') return t.playlist.title;
    return t.track.title;
  });

  let subtitle = $derived.by(() => {
    const t = target;
    if (!t) return '';
    if (t.kind === 'album') return tr('menu.subtitleAlbum', { artist: t.album.artistName });
    if (t.kind === 'playlist') {
      return tr('menu.subtitlePlaylist', { tracks: tr('common.tracks', { count: t.playlist.leafCount }) });
    }
    return tr('menu.subtitleTrack', { artist: t.track.artistName });
  });

  let items = $derived.by<MenuItem[]>(() => {
    const t = target;
    if (!t) return [];

    if (t.kind === 'album') {
      const album = t.album;
      const hasLocal = album.isDownloaded || album.downloadedCount > 0;
      const list: MenuItem[] = [
        {
          id: 'open',
          label: tr('menu.viewTracks'),
          icon: 'disc',
          action: () => {
            void libraryStore.openAlbum(album);
            uiStore.navigate('album-detail');
          },
        },
        {
          id: 'play',
          label: tr('menu.play'),
          icon: 'play',
          tone: 'accent',
          action: () => {
            void playbackStore.playAlbum(album.ratingKey, 0, false);
          },
        },
        {
          id: 'next',
          label: tr('menu.playNext'),
          icon: 'list-plus',
          action: () => {
            void playbackStore.enqueueAlbum(album.ratingKey, true);
            uiStore.showToast(tr('toast.willPlayNext', { title: album.title }));
          },
        },
        {
          id: 'append',
          label: tr('menu.addToQueue'),
          icon: 'list-end',
          action: () => {
            void playbackStore.enqueueAlbum(album.ratingKey, false);
            uiStore.showToast(tr('toast.addedToQueue', { title: album.title }));
          },
        },
      ];
      if (!album.isDownloaded) {
        list.push({
          id: 'download',
          label: tr('menu.downloadOffline'),
          icon: 'download',
          action: () => {
            void downloadsStore.downloadAlbum(album);
            uiStore.showToast(tr('toast.downloadQueued', { title: album.title }));
          },
        });
      }
      if (hasLocal) {
        list.push({
          id: 'remove-local',
          label: tr('menu.removeLocalCopy'),
          icon: 'trash',
          tone: 'danger',
          action: () => {
            void downloadsStore.removeAlbum(album.ratingKey).then(() => libraryStore.loadAlbums());
            uiStore.showToast(tr('toast.localCopyRemoved', { title: album.title }));
          },
        });
      }
      return list;
    }

    if (t.kind === 'playlist') {
      const pl = t.playlist;
      return [
        {
          id: 'open',
          label: tr('menu.viewTracks'),
          icon: 'list-music',
          action: () => {
            void libraryStore.openPlaylist(pl);
            uiStore.navigate('playlist-detail');
          },
        },
        {
          id: 'play',
          label: tr('menu.play'),
          icon: 'play',
          tone: 'accent',
          action: () => {
            void playbackStore.playPlaylist(pl.ratingKey, 0);
          },
        },
        {
          id: 'next',
          label: tr('menu.playNext'),
          icon: 'list-plus',
          action: () => {
            void playbackStore.enqueuePlaylist(pl.ratingKey, true);
            uiStore.showToast(tr('toast.willPlayNext', { title: pl.title }));
          },
        },
        {
          id: 'append',
          label: tr('menu.addToQueue'),
          icon: 'list-end',
          action: () => {
            void playbackStore.enqueuePlaylist(pl.ratingKey, false);
            uiStore.showToast(tr('toast.addedToQueue', { title: pl.title }));
          },
        },
        {
          id: 'download',
          label: tr('menu.downloadOffline'),
          icon: 'download',
          action: () => {
            void downloadsStore.downloadPlaylist(pl.ratingKey).then((count) => {
              uiStore.showToast(
                tr('toast.downloadingTracks', { tracks: tr('common.tracks', { count }), title: pl.title }),
              );
            });
          },
        },
        {
          id: 'remove-local',
          label: tr('menu.removeLocalCopies'),
          icon: 'trash',
          tone: 'danger',
          action: () => {
            void downloadsStore.removePlaylistDownloads(pl.ratingKey).then((n) => {
              uiStore.showToast(tr('toast.localCopiesRemoved', { count: n, title: pl.title }));
            });
          },
        },
      ];
    }

    const track = t.track;
    const isLocal = track.isLocal || downloadsStore.isLocalTrack(track.ratingKey);
    const list: MenuItem[] = [
      {
        id: 'play',
        label: tr('menu.play'),
        icon: 'play',
        tone: 'accent',
        action: () => {
          void playbackStore.playTrack(track, t.queue, t.startIndex);
        },
      },
      {
        id: 'next',
        label: tr('menu.playNext'),
        icon: 'list-plus',
        action: () => {
          void playbackStore.enqueue(track, true);
          uiStore.showToast(tr('toast.willPlayNext', { title: track.title }));
        },
      },
      {
        id: 'append',
        label: tr('menu.addToQueue'),
        icon: 'list-end',
        action: () => {
          void playbackStore.enqueue(track, false);
          uiStore.showToast(tr('toast.addedToQueue', { title: track.title }));
        },
      },
    ];
    if (isLocal) {
      list.push({
        id: 'remove-local',
        label: tr('menu.removeLocalCopy'),
        icon: 'trash',
        tone: 'danger',
        action: () => {
          void downloadsStore.removeTrack(track.ratingKey).then(() => {
            if (libraryStore.selectedAlbum) {
              void libraryStore.openAlbum(libraryStore.selectedAlbum);
            }
          });
          uiStore.showToast(tr('toast.localCopyRemoved', { title: track.title }));
        },
      });
    } else {
      list.push({
        id: 'download',
        label: tr('menu.downloadOffline'),
        icon: 'download',
        action: () => {
          void downloadsStore.downloadTrack(track, t.album);
          uiStore.showToast(tr('toast.downloadQueued', { title: track.title }));
        },
      });
    }
    return list;
  });

  // Clamp coordinates so menu stays fully inside the window
  let posStyle = $derived.by(() => {
    const t = target;
    if (!t) return '';
    const menuWidth = 236;
    const estHeight = 56 + items.length * 34;
    const vw = typeof window !== 'undefined' ? window.innerWidth : 1200;
    const vh = typeof window !== 'undefined' ? window.innerHeight : 800;
    const left = Math.max(8, Math.min(t.x + 4, vw - menuWidth - 8));
    const top = Math.max(8, Math.min(t.y + 4, vh - estHeight - 8));
    return `left:${left}px;top:${top}px;width:${menuWidth}px;`;
  });

  function focusItem(index: number) {
    focusedIdx = index;
    const buttons = menuEl?.querySelectorAll<HTMLButtonElement>('button[role="menuitem"]');
    buttons?.[index]?.focus();
  }

  $effect(() => {
    if (!target) return;
    const prevFocused = document.activeElement as HTMLElement | null;
    focusedIdx = 0;

    queueMicrotask(() => {
      focusItem(0);
    });

    const onPointerDown = (e: PointerEvent) => {
      if (menuEl && !menuEl.contains(e.target as Node)) {
        uiStore.closeActionMenu();
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        uiStore.closeActionMenu();
        if (prevFocused?.isConnected) prevFocused.focus();
      } else if (e.key === 'Tab') {
        e.preventDefault();
        e.stopPropagation();
        uiStore.closeActionMenu();
        if (prevFocused?.isConnected) prevFocused.focus();
      } else if (e.key === 'ArrowDown' || e.key === 'j') {
        e.preventDefault();
        e.stopPropagation();
        focusItem((focusedIdx + 1) % items.length);
      } else if (e.key === 'ArrowUp' || e.key === 'k') {
        e.preventDefault();
        e.stopPropagation();
        focusItem((focusedIdx - 1 + items.length) % items.length);
      } else if (e.key === 'Home') {
        e.preventDefault();
        e.stopPropagation();
        focusItem(0);
      } else if (e.key === 'End') {
        e.preventDefault();
        e.stopPropagation();
        focusItem(Math.max(0, items.length - 1));
      } else if (e.key === 'ArrowLeft' || e.key === 'h') {
        e.preventDefault();
        e.stopPropagation();
        uiStore.closeActionMenu();
        if (prevFocused?.isConnected) prevFocused.focus();
      } else if (e.key === 'ArrowRight' || e.key === 'l') {
        e.preventDefault();
        e.stopPropagation();
        const chosen = items[focusedIdx];
        if (chosen) {
          chosen.action();
          uiStore.closeActionMenu();
          if (prevFocused?.isConnected) prevFocused.focus();
        }
      } else if (e.key === 'Enter') {
        e.preventDefault();
        e.stopPropagation();
        const chosen = items[focusedIdx];
        if (chosen) {
          chosen.action();
          uiStore.closeActionMenu();
          if (prevFocused?.isConnected) prevFocused.focus();
        }
      }
    };

    window.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('keydown', onKeyDown, true);
      const active = document.activeElement;
      if (prevFocused?.isConnected && (!active || active === document.body || menuEl?.contains(active))) {
        prevFocused.focus();
      }
    };
  });
</script>

{#if target}
  <div
    bind:this={menuEl}
    role="menu"
    aria-label={tr('menu.actionsFor', { title })}
    style={posStyle}
    class="fixed z-50 overflow-hidden rounded-[6px] border border-[var(--outline-variant)] bg-[var(--surface-low)]"
  >
    <div class="border-b border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3 py-2">
      <div class="truncate font-[var(--font-display)] text-[12.5px] font-semibold text-[var(--on-surface)]">
        {title}
      </div>
      <div class="truncate text-[10.5px] text-[var(--on-surface-muted)]">
        {subtitle}
      </div>
    </div>

    <div class="flex flex-col gap-0.5 p-1">
      {#each items as item, idx (item.id)}
        <button
          type="button"
          role="menuitem"
          tabindex={idx === focusedIdx ? 0 : -1}
          onmouseenter={() => focusItem(idx)}
          onclick={() => {
            item.action();
            uiStore.closeActionMenu();
          }}
          class="flex w-full items-center gap-2.5 rounded-[4px] px-2.5 py-1.5 text-left text-[12px] font-medium transition-colors {idx === focusedIdx
            ? 'bg-[var(--surface-high)]'
            : 'hover:bg-[var(--surface)]'} {item.tone === 'danger'
            ? 'text-[var(--error)]'
            : item.tone === 'accent'
              ? 'text-[var(--on-surface)]'
              : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
        >
          <span
            class="flex shrink-0 items-center"
            style:color={item.tone === 'accent'
              ? 'var(--accent)'
              : item.tone === 'danger'
                ? 'var(--error)'
                : undefined}
          >
            <Icon name={item.icon} size={13} />
          </span>
          <span class="truncate">{item.label}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

<script lang="ts">
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, Artist, Playlist, Track } from '../types';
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

  type SearchScope = 'all' | 'artists' | 'albums' | 'songs' | 'playlists';
  type CommandActionId =
    | 'open-settings'
    | 'open-shortcuts'
    | 'open-now-playing'
    | 'open-library'
    | 'open-downloads'
    | 'toggle-queue'
    | 'toggle-mini'
    | 'toggle-offline';

  type SlashCommandIcon =
    | 'users'
    | 'disc'
    | 'play'
    | 'list-music'
    | 'settings'
    | 'keyboard'
    | 'library'
    | 'hard-drive'
    | 'panel-right'
    | 'refresh'
    | 'wifi-off';

  interface SlashCommandDef {
    command: string;
    aliases: string[];
    icon: SlashCommandIcon;
    label: () => string;
    hint?: string;
    scope?: Exclude<SearchScope, 'all'>;
    actionId?: CommandActionId;
  }

  const SLASH_COMMANDS: SlashCommandDef[] = [
    {
      command: '/artist',
      aliases: ['/artist', '/artists', '/artista', '/artistas'],
      icon: 'users',
      label: () => t('palette.cmdArtists'),
      hint: 'Tab',
      scope: 'artists',
    },
    {
      command: '/albums',
      aliases: ['/albums', '/album', '/albumes', '/álbumes', '/álbum'],
      icon: 'disc',
      label: () => t('palette.cmdAlbums'),
      hint: 'Tab',
      scope: 'albums',
    },
    {
      command: '/songs',
      aliases: ['/songs', '/song', '/tracks', '/track', '/canciones', '/cancion', '/canción', '/pistas'],
      icon: 'play',
      label: () => t('palette.cmdSongs'),
      hint: 'Tab',
      scope: 'songs',
    },
    {
      command: '/playlists',
      aliases: ['/playlists', '/playlist'],
      icon: 'list-music',
      label: () => t('palette.cmdPlaylists'),
      hint: 'Tab',
      scope: 'playlists',
    },
    {
      command: '/settings',
      aliases: ['/settings', '/ajustes', '/config'],
      icon: 'settings',
      label: () => t('palette.cmdSettings'),
      hint: 'Ctrl+,',
      actionId: 'open-settings',
    },
    {
      command: '/?',
      aliases: ['/?', '/help', '/ayuda', '/shortcuts', '/atajos'],
      icon: 'keyboard',
      label: () => t('palette.cmdHelp'),
      hint: '?',
      actionId: 'open-shortcuts',
    },
    {
      command: '/now',
      aliases: ['/now', '/playing', '/reproduccion', '/reproducción'],
      icon: 'disc',
      label: () => t('palette.cmdNowPlaying'),
      hint: '0',
      actionId: 'open-now-playing',
    },
    {
      command: '/library',
      aliases: ['/library', '/biblioteca'],
      icon: 'library',
      label: () => t('palette.cmdLibrary'),
      hint: '1',
      actionId: 'open-library',
    },
    {
      command: '/downloads',
      aliases: ['/downloads', '/descargas'],
      icon: 'hard-drive',
      label: () => t('palette.cmdDownloads'),
      hint: '5',
      actionId: 'open-downloads',
    },
    {
      command: '/queue',
      aliases: ['/queue', '/cola'],
      icon: 'panel-right',
      label: () => t('palette.cmdQueue'),
      hint: 'q',
      actionId: 'toggle-queue',
    },
    {
      command: '/mini',
      aliases: ['/mini'],
      icon: 'refresh',
      label: () => (uiStore.miniPlayer ? t('palette.exitMini') : t('palette.enterMini')),
      hint: 'Ctrl+M',
      actionId: 'toggle-mini',
    },
    {
      command: '/offline',
      aliases: ['/offline'],
      icon: 'wifi-off',
      label: () => t('palette.cmdOffline'),
      hint: 'o',
      actionId: 'toggle-offline',
    },
  ];

  type ParsedQuery =
    | { mode: 'search'; scope: SearchScope; term: string }
    | { mode: 'commands'; prefix: string };

  type PaletteItem =
    | { kind: 'artist'; artist: Artist }
    | { kind: 'album'; album: Album }
    | { kind: 'track'; track: Track }
    | { kind: 'playlist'; playlist: Playlist }
    | { kind: 'command'; def: SlashCommandDef }
    | { kind: 'action'; id: CommandActionId; label: string; hint: string; icon: SlashCommandIcon };

  function parseInput(raw: string): ParsedQuery {
    const trimmedStart = raw.trimStart();
    if (!trimmedStart.startsWith('/')) {
      return { mode: 'search', scope: 'all', term: raw.trim() };
    }

    const spaceIdx = trimmedStart.search(/\s/);
    const token = (spaceIdx === -1 ? trimmedStart : trimmedStart.slice(0, spaceIdx)).toLowerCase();
    const rest = spaceIdx === -1 ? '' : trimmedStart.slice(spaceIdx + 1).trim();

    const exactFilter = SLASH_COMMANDS.find((cmd) => cmd.scope && cmd.aliases.includes(token));
    if (exactFilter?.scope) {
      return { mode: 'search', scope: exactFilter.scope, term: rest };
    }

    return { mode: 'commands', prefix: token };
  }

  let parsed = $derived(parseInput(query));

  function dedupeByKey<T extends { ratingKey: string }>(primary: T[], fallback: T[]): T[] {
    const seen = new Set<string>();
    const out: T[] = [];
    for (const item of primary) {
      if (!seen.has(item.ratingKey)) {
        seen.add(item.ratingKey);
        out.push(item);
      }
    }
    for (const item of fallback) {
      if (!seen.has(item.ratingKey)) {
        seen.add(item.ratingKey);
        out.push(item);
      }
    }
    return out;
  }

  let items = $derived.by<PaletteItem[]>(() => {
    const out: PaletteItem[] = [];

    if (parsed.mode === 'commands') {
      const prefix = parsed.prefix;
      const matching = SLASH_COMMANDS.filter((cmd) =>
        prefix === '/'
          ? true
          : cmd.aliases.some((alias) => alias.startsWith(prefix)) ||
            cmd.label().toLowerCase().includes(prefix.slice(1)),
      );
      for (const def of matching) {
        out.push({ kind: 'command', def });
      }
      return out;
    }

    const scope = parsed.scope;
    const term = parsed.term;
    const q = term.toLowerCase();

    if (scope === 'all' && q.length === 0) {
      for (const artist of libraryStore.artists.slice(0, 3)) {
        out.push({ kind: 'artist', artist });
      }
      for (const album of libraryStore.albums.slice(0, 5)) {
        out.push({ kind: 'album', album });
      }
      out.push({
        kind: 'action',
        id: 'toggle-mini',
        label: uiStore.miniPlayer ? t('palette.exitMini') : t('palette.enterMini'),
        hint: 'Ctrl+M',
        icon: 'refresh',
      });
      out.push({
        kind: 'action',
        id: 'open-settings',
        label: t('palette.openSettings'),
        hint: 'Ctrl+,',
        icon: 'settings',
      });
      out.push({
        kind: 'action',
        id: 'open-shortcuts',
        label: t('palette.openShortcuts'),
        hint: '?',
        icon: 'keyboard',
      });
      return out;
    }

    if (scope === 'artists') {
      if (q.length === 0) {
        for (const artist of libraryStore.artists.slice(0, 60)) {
          out.push({ kind: 'artist', artist });
        }
      } else {
        const localArtists = libraryStore.artists.filter((a) => a.title.toLowerCase().includes(q));
        for (const artist of dedupeByKey(libraryStore.searchResults.artists, localArtists)) {
          out.push({ kind: 'artist', artist });
        }
      }
      return out;
    }

    if (scope === 'albums') {
      if (q.length === 0) {
        for (const album of libraryStore.albums.slice(0, 60)) {
          out.push({ kind: 'album', album });
        }
      } else {
        const localAlbums = libraryStore.albums.filter(
          (a) => a.title.toLowerCase().includes(q) || a.artistName.toLowerCase().includes(q),
        );
        for (const album of dedupeByKey(libraryStore.searchResults.albums, localAlbums)) {
          out.push({ kind: 'album', album });
        }
      }
      return out;
    }

    if (scope === 'songs') {
      if (q.length > 0) {
        for (const track of libraryStore.searchResults.tracks) {
          out.push({ kind: 'track', track });
        }
      }
      return out;
    }

    if (scope === 'playlists') {
      if (q.length === 0) {
        for (const playlist of libraryStore.playlists.slice(0, 60)) {
          out.push({ kind: 'playlist', playlist });
        }
      } else {
        const localPlaylists = libraryStore.playlists.filter((p) => p.title.toLowerCase().includes(q));
        for (const playlist of dedupeByKey(libraryStore.searchResults.playlists, localPlaylists)) {
          out.push({ kind: 'playlist', playlist });
        }
      }
      return out;
    }

    // Standard full search (artists + albums + tracks + playlists)
    const localArtists = libraryStore.artists
      .filter((a) => a.title.toLowerCase().includes(q))
      .slice(0, 8);
    for (const artist of dedupeByKey(libraryStore.searchResults.artists, localArtists)) {
      out.push({ kind: 'artist', artist });
    }

    const localAlbums = libraryStore.albums
      .filter((a) => a.title.toLowerCase().includes(q) || a.artistName.toLowerCase().includes(q))
      .slice(0, 10);
    for (const album of dedupeByKey(libraryStore.searchResults.albums, localAlbums)) {
      out.push({ kind: 'album', album });
    }

    for (const track of libraryStore.searchResults.tracks) {
      out.push({ kind: 'track', track });
    }

    const localPlaylists = libraryStore.playlists
      .filter((p) => p.title.toLowerCase().includes(q))
      .slice(0, 6);
    for (const playlist of dedupeByKey(libraryStore.searchResults.playlists, localPlaylists)) {
      out.push({ kind: 'playlist', playlist });
    }

    return out;
  });

  let headerLabel = $derived.by(() => {
    if (parsed.mode === 'commands') return t('palette.commands');
    if (parsed.scope === 'artists') return t('palette.filterArtists');
    if (parsed.scope === 'albums') return t('palette.filterAlbums');
    if (parsed.scope === 'songs') return t('palette.filterSongs');
    if (parsed.scope === 'playlists') return t('palette.filterPlaylists');
    return t('palette.matches');
  });

  $effect(() => {
    if (selectedIdx >= items.length) {
      selectedIdx = Math.max(0, items.length - 1);
    }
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

  function artistCover(artist: Artist): string | null {
    return libraryStore.getCoverUrl(null, artist.thumbKey, 120);
  }

  function scheduleSearchForInput(raw: string) {
    if (debounceTimer) clearTimeout(debounceTimer);
    const nextParsed = parseInput(raw);
    if (nextParsed.mode !== 'search') return;
    const term = nextParsed.term;
    if (!term) {
      void libraryStore.search('');
      return;
    }
    debounceTimer = setTimeout(() => {
      void libraryStore.search(term);
    }, 160);
  }

  function handleQueryInput(e: Event) {
    query = (e.currentTarget as HTMLInputElement).value;
    selectedIdx = 0;
    if (resultsEl) resultsEl.scrollTop = 0;
    scheduleSearchForInput(query);
  }

  function applyFilterCommand(command: string) {
    query = `${command} `;
    selectedIdx = 0;
    if (resultsEl) resultsEl.scrollTop = 0;
    scheduleSearchForInput(query);
    queueMicrotask(() => {
      if (inputEl) {
        inputEl.focus();
        inputEl.setSelectionRange(query.length, query.length);
      }
    });
  }

  function selectByKeyboard(nextIdx: number) {
    selectedIdx = nextIdx;
    const itemEl = listEl?.children[nextIdx] as HTMLElement | undefined;
    itemEl?.scrollIntoView({ block: 'nearest' });
  }

  function runAction(id: CommandActionId) {
    if (id === 'toggle-mini') {
      void uiStore.toggleMiniPlayer();
      uiStore.closePalette();
    } else if (id === 'open-settings') {
      uiStore.navigate('settings');
      uiStore.closePalette();
    } else if (id === 'open-shortcuts') {
      uiStore.openShortcuts();
    } else if (id === 'open-now-playing') {
      uiStore.navigate('now-playing');
      uiStore.closePalette();
    } else if (id === 'open-library') {
      if (libraryStore.activeArtistFilter) {
        void libraryStore.clearArtistFilter();
      }
      uiStore.navigate('library');
      uiStore.closePalette();
    } else if (id === 'open-downloads') {
      uiStore.navigate('downloads');
      uiStore.closePalette();
    } else if (id === 'toggle-queue') {
      uiStore.queueOpen = !uiStore.queueOpen;
      uiStore.closePalette();
    } else if (id === 'toggle-offline') {
      void authStore.toggleOfflineOnly().then(() => libraryStore.loadAlbums());
      uiStore.closePalette();
    }
  }

  function executeItem(item: PaletteItem) {
    if (item.kind === 'artist') {
      void libraryStore.loadAlbums({ ratingKey: item.artist.ratingKey, title: item.artist.title });
      uiStore.navigate('albums');
      uiStore.closePalette();
    } else if (item.kind === 'album') {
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
    } else if (item.kind === 'command') {
      if (item.def.scope) {
        applyFilterCommand(item.def.command);
      } else if (item.def.actionId) {
        runAction(item.def.actionId);
      }
    } else {
      runAction(item.id);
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
    if (e.key === 'Tab' && parsed.mode === 'commands') {
      const target = items[selectedIdx];
      if (target?.kind === 'command') {
        e.preventDefault();
        if (target.def.scope) {
          applyFilterCommand(target.def.command);
        } else {
          query = target.def.command;
        }
      }
      return;
    }
    if (e.key === 'ArrowDown' || (e.key === 'j' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      if (items.length > 0) {
        selectByKeyboard(Math.min(items.length - 1, selectedIdx + 1));
      }
    } else if (e.key === 'ArrowUp' || (e.key === 'k' && (e.ctrlKey || document.activeElement !== inputEl))) {
      e.preventDefault();
      if (items.length > 0) {
        selectByKeyboard(Math.max(0, selectedIdx - 1));
      }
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
      <span class="flex items-center gap-2">
        <span style:color={parsed.mode === 'search' && parsed.scope !== 'all' ? 'var(--accent)' : undefined}>
          {headerLabel}
        </span>
        {#if parsed.mode === 'search' && parsed.scope !== 'all'}
          <button
            type="button"
            onclick={() => {
              query = parsed.term;
              selectedIdx = 0;
              scheduleSearchForInput(query);
              inputEl?.focus();
            }}
            class="cursor-pointer rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-1.5 py-0.25 text-[10px] text-[var(--on-surface-muted)] hover:border-[var(--accent)] hover:text-[var(--on-surface)]"
          >
            ×
          </button>
        {/if}
      </span>
      <span>{t('palette.results', { count: items.length })}</span>
    </div>

    {#if items.length === 0}
      <div class="px-3 py-8 text-center text-[12.5px] text-[var(--on-surface-muted)]">
        {#if parsed.mode === 'search' && parsed.scope === 'songs' && parsed.term.length === 0}
          {t('palette.typeToSearchSongs')}
        {:else}
          {t('palette.noResults')}
        {/if}
      </div>
    {:else}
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
              {#if item.kind === 'artist'}
                <div class="flex min-w-0 items-center gap-3">
                  <div class="h-9 w-9 shrink-0 overflow-hidden rounded-full border border-[var(--outline-variant)] bg-[var(--surface-high)]">
                    {#if artistCover(item.artist)}
                      <img src={artistCover(item.artist)} alt={item.artist.title} width="36" height="36" class="h-full w-full object-cover" />
                    {:else}
                      <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
                        <Icon name="users" size={14} />
                      </div>
                    {/if}
                  </div>
                  <div class="min-w-0">
                    <div class="truncate text-[13px] font-medium text-[var(--on-surface)]">{item.artist.title}</div>
                    <div class="truncate text-[11px] text-[var(--on-surface-muted)]">
                      {t('palette.artist')}{item.artist.albumCount != null ? ` · ${t('common.albums', { count: item.artist.albumCount })}` : ''}
                    </div>
                  </div>
                </div>
                <div class="flex shrink-0 items-center gap-2">
                  {#if idx === selectedIdx}
                    <span class="rounded-[3px] bg-[var(--primary)] px-1.5 py-0.5 text-[10.5px] font-semibold text-[var(--on-primary)] limusc-mono-nums">
                      Enter
                    </span>
                  {:else}
                    <span class="text-[11px] text-[var(--outline)]">{t('palette.artist')}</span>
                  {/if}
                </div>
              {:else if item.kind === 'album'}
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
              {:else if item.kind === 'command'}
                <div class="flex min-w-0 items-center gap-2.5">
                  <Icon name={item.def.icon} size={13} class="shrink-0 text-[var(--on-surface-muted)]" />
                  <span class="shrink-0 font-semibold limusc-mono-nums text-[12px]" style:color="var(--accent)">
                    {item.def.command}
                  </span>
                  <span class="truncate text-[12px] text-[var(--on-surface)]">{item.def.label()}</span>
                </div>
                {#if item.def.hint}
                  <span class="shrink-0 text-[10.5px] text-[var(--outline)] limusc-mono-nums">{item.def.hint}</span>
                {/if}
              {:else}
                <div class="flex min-w-0 items-center gap-2.5">
                  <Icon name={item.icon} size={13} class="shrink-0 text-[var(--on-surface-muted)]" />
                  <span class="truncate text-[12px] text-[var(--on-surface)]">{item.label}</span>
                </div>
                <span class="shrink-0 text-[10.5px] text-[var(--outline)] limusc-mono-nums">{item.hint}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  <div class="flex items-center justify-between border-t border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3.5 py-2 text-[11px] text-[var(--on-surface-muted)]">
    <div class="flex items-center gap-2.5">
      <span class="flex items-center gap-1"><span class="limusc-kbd">/</span> {t('palette.hintCommands')}</span>
      <span class="flex items-center gap-1"><span class="limusc-kbd">↑↓</span> {t('view.hintNavigate')}</span>
      <span class="flex items-center gap-1"><span class="limusc-kbd">Enter</span> {t('view.hintOpen')}</span>
    </div>
    <span class="limusc-mono-nums text-[var(--outline)]">
      {t('palette.theme', {
        mode: themeStore.mode === 'chameleon' ? t('settings.chameleon') : t('settings.custom'),
        scheme: themeStore.scheme === 'light' ? t('settings.light') : t('settings.dark'),
      })}
    </span>
  </div>
</dialog>

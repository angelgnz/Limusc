<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { dragStore } from '../stores/drag.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { Album, Track } from '../types';
  import { formatAlbumDuration, formatSpecsDetail, formatTimeMs } from '../utils/format';
  import Icon from './Icon.svelte';

  interface Props {
    album: Album;
    tracks: Track[];
  }

  let { album, tracks }: Props = $props();

  let coverUrl = $derived(libraryStore.getCoverUrl(album.coverPath, album.thumbKey, 400));
  let firstSpecs = $derived(tracks[0]?.specs ?? null);
  let allLocal = $derived(tracks.length > 0 && tracks.every((t) => t.isLocal || downloadsStore.isLocalTrack(t.ratingKey)));

  function playFrom(index: number) {
    const track = tracks[index];
    if (!track) return;
    void playbackStore.playTrack(track, tracks, index);
  }

  async function openArtist() {
    const opened = await libraryStore.openArtistAlbums(
      album.artistRatingKey ?? tracks[0]?.artistRatingKey,
      album.artistName,
      album.provider,
    );
    if (opened) {
      uiStore.navigate('albums');
    }
  }

  function handleDownloadAlbum() {
    if (allLocal) {
      void downloadsStore.removeAlbum(album.ratingKey).then(() => libraryStore.openAlbum(album));
      uiStore.showToast(t('toast.removedFromLocal', { title: album.title }));
    } else {
      void downloadsStore.downloadAlbum(album);
      uiStore.showToast(
        t('toast.downloadingTracks', { tracks: t('common.tracks', { count: tracks.length }), title: album.title }),
      );
    }
  }

  function isCurrentTrack(track: Track): boolean {
    return playbackStore.currentTrack?.ratingKey === track.ratingKey;
  }

  function isLocalTrack(track: Track): boolean {
    return track.isLocal || downloadsStore.isLocalTrack(track.ratingKey);
  }

  function trackDlStatus(track: Track) {
    return downloadsStore.trackProgress(track.ratingKey);
  }

  function handleTrackDownload(track: Track) {
    if (isLocalTrack(track)) {
      void downloadsStore.removeTrack(track.ratingKey).then(() => libraryStore.openAlbum(album));
    } else {
      void downloadsStore.downloadTrack(track, album);
    }
  }
</script>

<section class="flex h-full flex-col overflow-hidden">
  <div class="flex shrink-0 items-center justify-between border-b border-[var(--outline-variant)] px-5 py-2.5">
    <button
      type="button"
      onclick={() => uiStore.navigate(uiStore.lastListView)}
      class="flex items-center gap-2 rounded-[4px] border border-transparent px-2 py-1 text-[12px] text-[var(--on-surface-muted)] hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)] hover:text-[var(--on-surface)]"
    >
      <Icon name="arrow-left" size={14} />
      <span>{uiStore.lastListView === 'albums' ? t('nav.backToAlbums') : uiStore.lastListView === 'downloads' ? t('nav.backToDownloads') : t('nav.backToLibrary')}</span>
    </button>

    <div class="hidden items-center gap-2 text-[11px] text-[var(--on-surface-muted)] sm:flex">
      <span class="limusc-kbd">j/k</span><span>/</span><span class="limusc-kbd">↑↓</span><span>{t('view.hintNavigate')}</span>
      <span class="limusc-kbd">Enter</span><span>{t('view.hintPlay')}</span>
      <span class="limusc-kbd">d</span><span>{t('view.hintDownload')}</span>
      <button
        type="button"
        onclick={() => uiStore.openShortcuts()}
        aria-label={t('shortcuts.title')}
        class="flex items-center gap-1 rounded-[3px] hover:text-[var(--on-surface)]"
      >
        <span class="limusc-kbd">?</span><span>{t('view.hintShortcuts')}</span>
      </button>
    </div>
  </div>

  <div class="flex-1 overflow-y-auto">
    <!-- Album Header tinted subtly by chameleon cover tones -->
    <div
      class="flex flex-col gap-5 border-b border-[var(--outline-variant)] p-5 sm:flex-row sm:items-end limusc-morph"
      style:background="var(--bg-tint)"
    >
      <div class="h-40 w-40 shrink-0 overflow-hidden rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
        {#if coverUrl}
          <img src={coverUrl} alt={album.title} width="160" height="160" class="h-full w-full object-cover" />
        {:else}
          <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
            <Icon name="disc" size={40} />
          </div>
        {/if}
      </div>

      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)] limusc-mono-nums">
          {t('album.header', {
            provider: album.provider === 'jellyfin' ? 'Jellyfin' : 'Plex',
            year: album.year ?? '—',
            tracks: t('common.tracks', { count: tracks.length }),
            duration: formatAlbumDuration(tracks),
          })}
        </div>
        <h1 class="truncate font-[var(--font-display)] text-[28px] font-bold tracking-[-0.025em] text-[var(--on-surface)]">
          {album.title}
        </h1>
        <div class="flex flex-wrap items-center gap-2 text-[13.5px] text-[var(--on-surface-muted)]">
          <button
            type="button"
            onclick={() => void openArtist()}
            title={t('view.viewArtistAlbums', { artist: album.artistName })}
            class="cursor-pointer font-medium text-[var(--on-surface)] transition-colors hover:text-[var(--accent)] hover:underline"
          >
            {album.artistName}
          </button>
          <span>•</span>
          <span class="text-[12px] limusc-mono-nums" style:color="var(--accent)">
            {formatSpecsDetail(firstSpecs)} • Gapless
          </span>
        </div>

        <div class="mt-2 flex flex-wrap items-center gap-2">
          <button
            type="button"
            onclick={() => playbackStore.playAlbum(album.ratingKey, 0, false)}
            class="flex items-center gap-2 rounded-[4px] px-3.5 py-1.5 text-[12.5px] font-semibold limusc-morph"
            style:background-color="var(--accent)"
            style:color="var(--accent-on)"
          >
            <Icon name="play" size={13} />
            {t('common.play')}
          </button>

          <button
            type="button"
            onclick={() => playbackStore.playAlbum(album.ratingKey, 0, true)}
            class="flex items-center gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12.5px] font-medium text-[var(--on-surface)] hover:border-[var(--outline)]"
          >
            <Icon name="shuffle" size={13} />
            {t('common.shuffle')}
          </button>

          <button
            type="button"
            onclick={handleDownloadAlbum}
            class="flex items-center gap-2 rounded-[4px] border px-3 py-1.5 text-[12.5px] font-medium transition-colors {allLocal
              ? 'border-[var(--secondary-container)] bg-[var(--secondary-container)] text-[var(--on-secondary-container)]'
              : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)] hover:border-[var(--outline)]'}"
          >
            <Icon name={allLocal ? 'check' : 'download'} size={13} />
            {allLocal ? t('album.downloaded') : t('album.download')}
          </button>
        </div>
      </div>
    </div>

    <!-- Track table -->
    <div class="p-4">
      {#if libraryStore.albumTracksLoading && tracks.length === 0}
        <div class="flex flex-col gap-1.5" aria-busy="true" aria-label={t('album.loadingTracks')}>
          {#each Array(6) as _, i (i)}
            <div class="h-9 w-full rounded-[3px] border border-[var(--outline-variant)]/50 bg-[var(--surface-low)]"></div>
          {/each}
        </div>
      {:else if libraryStore.albumTracksError && tracks.length === 0}
        <div role="alert" class="flex flex-col items-center justify-center rounded-[4px] border border-[var(--error)] bg-[var(--error-container)]/40 px-6 py-12 text-center">
          <Icon name="alert-triangle" size={24} class="text-[var(--error)]" />
          <p class="mt-2.5 text-[13px] font-medium text-[var(--on-surface)]">{t('album.loadError')}</p>
          <p class="mt-1 max-w-md text-[12px] text-[var(--on-surface-muted)]">{libraryStore.albumTracksError}</p>
          <button
            type="button"
            onclick={() => void libraryStore.openAlbum(album)}
            class="mt-3 rounded-[4px] border border-[var(--error)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] hover:bg-[var(--error-container)]"
          >
            {t('common.retry')}
          </button>
        </div>
      {:else if tracks.length === 0}
        <div class="rounded-[4px] border border-dashed border-[var(--outline-variant)] bg-[var(--surface-low)] px-6 py-10 text-center text-[13px] text-[var(--on-surface-muted)]">
          {t('album.empty')}
        </div>
      {:else}
        <table class="w-full border-collapse text-left text-[12.5px]">
          <thead>
            <tr class="border-b border-[var(--outline-variant)] text-[11px] font-medium text-[var(--on-surface-muted)] limusc-mono-nums">
              <th class="w-10 px-2 py-2">#</th>
              <th class="px-2 py-2">{t('album.colTitle')}</th>
              <th class="hidden px-2 py-2 md:table-cell">{t('album.colFormat')}</th>
              <th class="w-32 px-2 py-2">{t('album.colStatus')}</th>
              <th class="w-16 px-2 py-2 text-right">{t('album.colDuration')}</th>
            </tr>
          </thead>
          <tbody>
            {#each tracks as track, idx (track.ratingKey)}
              <tr
                data-cursor-active={uiStore.cursorIndex === idx ? 'true' : undefined}
                onpointerdown={(e) => dragStore.beginPotentialDrag(e, { kind: 'track', track, album })}
                onclick={(e) => {
                  if ((e.target as HTMLElement).closest('button')) return;
                  if (dragStore.consumeRecentDrag()) return;
                  uiStore.cursorIndex = idx;
                  playFrom(idx);
                }}
                oncontextmenu={(e) => {
                  e.preventDefault();
                  uiStore.cursorIndex = idx;
                  uiStore.openActionMenu({
                    kind: 'track',
                    track,
                    album,
                    queue: tracks,
                    startIndex: idx,
                    x: e.clientX,
                    y: e.clientY,
                  });
                }}
                class="limusc-draggable cursor-pointer border-b border-[var(--outline-variant)]/50 transition-colors duration-[80ms] {uiStore.cursorIndex === idx
                  ? 'bg-[var(--surface)]'
                  : 'hover:bg-[var(--surface-low)]'}"
              >
                <td class="px-2 py-2.5 limusc-mono-nums {isCurrentTrack(track) ? 'font-bold' : 'text-[var(--on-surface-muted)]'}" style:color={isCurrentTrack(track) ? 'var(--accent)' : undefined}>
                  {track.trackIndex ?? idx + 1}
                </td>
                <td class="px-2 py-2.5">
                  <button
                    type="button"
                    aria-current={isCurrentTrack(track) ? 'true' : undefined}
                    onclick={(e) => {
                      e.stopPropagation();
                      if (dragStore.consumeRecentDrag()) return;
                      uiStore.cursorIndex = idx;
                      playFrom(idx);
                    }}
                    class="block w-full truncate text-left font-medium {isCurrentTrack(track) ? '' : 'text-[var(--on-surface)]'}"
                    style:color={isCurrentTrack(track) ? 'var(--accent)' : undefined}
                  >
                    {track.title}
                  </button>
                </td>
                <td class="hidden px-2 py-2.5 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums md:table-cell">
                  {formatSpecsDetail(track.specs)}
                </td>
                <td class="px-2 py-2.5">
                  {#if trackDlStatus(track)?.status === 'downloading' || trackDlStatus(track)?.status === 'queued'}
                    <span class="flex items-center gap-1.5 text-[11px] text-[var(--tertiary)] limusc-mono-nums">
                      <span>{trackDlStatus(track)?.status === 'queued' ? t('album.queued') : `${Math.round(trackDlStatus(track)?.percent ?? 0)}%`}</span>
                    </span>
                  {:else if isLocalTrack(track)}
                    <button
                      type="button"
                      data-no-drag
                      onclick={(e) => {
                        e.stopPropagation();
                        handleTrackDownload(track);
                      }}
                      title={t('album.removeLocalCopy')}
                      class="flex min-h-6 items-center gap-1 rounded-[3px] border border-[var(--secondary-container)] bg-[var(--secondary-container)] px-1.5 py-0.5 text-[10.5px] font-medium text-[var(--on-secondary-container)]"
                    >
                      <Icon name="check" size={11} />
                      {t('common.local')}
                    </button>
                  {:else}
                    <button
                      type="button"
                      data-no-drag
                      onclick={(e) => {
                        e.stopPropagation();
                        handleTrackDownload(track);
                      }}
                      class="flex min-h-6 items-center gap-1 rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-1.5 py-0.5 text-[10.5px] text-[var(--on-surface-muted)] hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
                    >
                      <Icon name="download" size={11} />
                      {t('album.trackDownload')}
                    </button>
                  {/if}
                </td>
                <td class="px-2 py-2.5 text-right text-[11.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
                  {formatTimeMs(track.durationMs)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>
</section>

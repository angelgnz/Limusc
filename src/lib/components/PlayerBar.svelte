<script lang="ts">
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import { formatSpecsShort, formatTimeMs } from '../utils/format';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte';

  let track = $derived(playbackStore.currentTrack);
  let isPlaying = $derived(playbackStore.snapshot.status === 'playing');
  let coverUrl = $derived(track ? libraryStore.getCoverUrl(track.coverPath, track.thumbKey) : null);

  let isScrubbing = $state(false);

  function seekAtPointer(e: PointerEvent) {
    const target = e.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    if (rect.width <= 0) return;
    const pct = ((e.clientX - rect.left) / rect.width) * 100;
    void playbackStore.seekPercent(Math.max(0, Math.min(100, pct)));
  }

  function handleSeekPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    isScrubbing = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    seekAtPointer(e);
  }

  function handleSeekPointerMove(e: PointerEvent) {
    if (!isScrubbing) return;
    seekAtPointer(e);
  }

  function handleSeekPointerUp(e: PointerEvent) {
    if (!isScrubbing) return;
    isScrubbing = false;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      // ignore if already released
    }
  }

  function handleSeekKey(e: KeyboardEvent) {
    if (e.key === 'ArrowRight') {
      e.preventDefault();
      void playbackStore.seekPercent(Math.min(100, playbackStore.progressPercent + 3));
    } else if (e.key === 'ArrowLeft') {
      e.preventDefault();
      void playbackStore.seekPercent(Math.max(0, playbackStore.progressPercent - 3));
    } else if (e.key === 'PageUp') {
      e.preventDefault();
      void playbackStore.seekPercent(Math.min(100, playbackStore.progressPercent + 10));
    } else if (e.key === 'PageDown') {
      e.preventDefault();
      void playbackStore.seekPercent(Math.max(0, playbackStore.progressPercent - 10));
    } else if (e.key === 'Home') {
      e.preventDefault();
      void playbackStore.seekPercent(0);
    } else if (e.key === 'End') {
      e.preventDefault();
      void playbackStore.seekPercent(100);
    }
  }
</script>

<footer class="relative shrink-0 border-t border-[var(--outline-variant)] bg-[var(--surface-tint)] limusc-morph">
  <!-- Interactive 2px progress line along top edge with 12px pointer hit area -->
  <div
    role="slider"
    tabindex="0"
    aria-label={t('player.progress')}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(playbackStore.progressPercent)}
    aria-valuetext={t('player.progressValue', { position: formatTimeMs(playbackStore.snapshot.positionMs), duration: formatTimeMs(playbackStore.snapshot.durationMs) })}
    onpointerdown={handleSeekPointerDown}
    onpointermove={handleSeekPointerMove}
    onpointerup={handleSeekPointerUp}
    onpointercancel={handleSeekPointerUp}
    onkeydown={handleSeekKey}
    class="group absolute inset-x-0 -top-[5px] h-[12px] cursor-pointer touch-none"
  >
    <div class="absolute inset-x-0 top-[4px] h-[2px] bg-[var(--surface-highest)]">
      <div
        class="h-full transition-[width] duration-150"
        style:width="{playbackStore.progressPercent}%"
        style:background-color="var(--accent)"
      ></div>
    </div>
  </div>

  <div class="grid h-[64px] grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-3 px-3.5">
    <!-- Left: current track info -->
    <div class="flex min-w-0 items-center gap-3">
      <button
        type="button"
        onclick={() => uiStore.navigate('now-playing')}
        class="h-10 w-10 shrink-0 overflow-hidden rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface-high)]"
        aria-label={t('player.openNowPlaying')}
      >
        {#if coverUrl}
          <img src={coverUrl} alt={track?.albumTitle ?? t('common.coverArt')} width="40" height="40" class="h-full w-full object-cover" />
        {:else}
          <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
            <Icon name="disc" size={18} />
          </div>
        {/if}
      </button>

      <div class="min-w-0 flex-1">
        {#if track}
          <div class="flex items-center gap-2 truncate">
            <span class="truncate font-[var(--font-display)] text-[13px] font-semibold text-[var(--on-surface)]">
              {track.title}
            </span>
            {#if playbackStore.snapshot.currentSource === 'local'}
              <span class="shrink-0 rounded-[2px] border border-[var(--secondary-container)] bg-[var(--secondary-container)] px-1 py-0 text-[9.5px] text-[var(--on-secondary-container)] limusc-mono-nums">
                {t('common.local').toUpperCase()}
              </span>
            {/if}
          </div>
          <div class="truncate text-[11.5px] text-[var(--on-surface-muted)]">
            {track.artistName} · {track.albumTitle}
          </div>
        {:else}
          <div class="text-[12.5px] text-[var(--on-surface-muted)]">{t('common.noActiveTrack')}</div>
          <div class="text-[11px] text-[var(--outline)]">{t('player.emptyHint')}</div>
        {/if}
      </div>
    </div>

    <!-- Center: transport controls -->
    <div class="flex items-center gap-2">
      <button
        type="button"
        onclick={() => playbackStore.prev()}
        aria-label={t('player.previous')}
        class="flex h-8 w-8 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface-muted)] hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
      >
        <Icon name="prev" size={13} />
      </button>
      <button
        type="button"
        onclick={() => playbackStore.togglePause()}
        aria-label={isPlaying ? t('player.pause') : t('player.play')}
        class="flex h-9 w-9 items-center justify-center rounded-[4px] border border-transparent limusc-morph"
        style:background-color="var(--accent)"
        style:color="var(--accent-on)"
      >
        <Icon name={isPlaying ? 'pause' : 'play'} size={15} />
      </button>
      <button
        type="button"
        onclick={() => playbackStore.next()}
        aria-label={t('player.next')}
        class="flex h-8 w-8 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface-muted)] hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
      >
        <Icon name="next" size={13} />
      </button>
    </div>

    <!-- Right: next track pill, times, format, volume -->
    <div class="flex min-w-0 items-center justify-end gap-2.5">
      {#if playbackStore.nextTrack}
        <button
          type="button"
          onclick={() => (uiStore.queueOpen = true)}
          class="hidden max-w-[190px] items-center gap-1.5 truncate rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-2 py-1 text-[11px] text-[var(--on-surface-muted)] hover:text-[var(--on-surface)] xl:flex"
          title={t('player.nextInQueue')}
        >
          <Icon name="list-music" size={12} />
          <span class="truncate">{t('player.nextTrack', { title: playbackStore.nextTrack.title })}</span>
        </button>
      {/if}

      <div class="shrink-0 text-[12px] text-[var(--on-surface)] limusc-mono-nums">
        <span>{formatTimeMs(playbackStore.snapshot.positionMs)}</span>
        <span class="mx-1 text-[var(--outline)]">/</span>
        <span class="text-[var(--on-surface-muted)]">{formatTimeMs(playbackStore.snapshot.durationMs)}</span>
      </div>

      {#if track}
        <span
          class="hidden shrink-0 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-2 py-1 text-[11px] limusc-mono-nums sm:inline-flex"
          style:color="var(--accent)"
        >
          {formatSpecsShort(track.specs)}
        </span>
      {/if}

      <div class="hidden items-center gap-1.5 md:flex">
        <button
          type="button"
          onclick={() => playbackStore.setVolume(playbackStore.snapshot.volume > 0 ? 0 : 85)}
          aria-label={playbackStore.snapshot.volume === 0 ? t('player.unmute') : t('player.mute')}
          class="flex h-7 w-7 items-center justify-center rounded-[4px] text-[var(--on-surface-muted)] hover:bg-[var(--surface)] hover:text-[var(--on-surface)]"
        >
          <Icon name={playbackStore.snapshot.volume === 0 ? 'volume-x' : 'volume'} size={14} />
        </button>
        <input
          type="range"
          min="0"
          max="100"
          step="1"
          aria-label={t('player.volume')}
          value={playbackStore.snapshot.volume}
          oninput={(e) => playbackStore.setVolume(Number((e.currentTarget as HTMLInputElement).value))}
          class="limusc-range h-1 w-16 cursor-pointer"
        />
      </div>
    </div>
  </div>
</footer>

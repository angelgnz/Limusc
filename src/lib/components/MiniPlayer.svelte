<script lang="ts">
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import { formatSpecsShort, formatTimeMs } from '../utils/format';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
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

<div class="flex h-full w-full flex-col justify-between bg-[var(--bg-tint)] p-3 limusc-morph">
  <div data-tauri-drag-region class="flex items-center justify-between gap-2">
    <div class="flex items-center gap-1.5 text-[10.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
      <Logo size={13} class="shrink-0 text-[var(--accent)]" />
      <span class="font-semibold text-[var(--on-surface)]">LIMUSC</span>
      {#if track}
        <span>· {formatSpecsShort(track.specs)}</span>
      {/if}
    </div>
    <div class="flex items-center gap-1">
      <button
        type="button"
        aria-pressed={uiStore.alwaysOnTop}
        onclick={() => uiStore.toggleAlwaysOnTop()}
        aria-label={t('mini.pin')}
        title={t('mini.pinTooltip')}
        class="flex h-6 w-6 items-center justify-center rounded-[3px] border {uiStore.alwaysOnTop
          ? 'border-[var(--accent)] text-[var(--accent)]'
          : 'border-transparent text-[var(--on-surface-muted)] hover:bg-[var(--surface)]'}"
      >
        <Icon name="pin" size={12} />
      </button>
      <button
        type="button"
        onclick={() => uiStore.toggleMiniPlayer()}
        aria-label={t('mini.expandLabel')}
        title={t('mini.expandTooltip')}
        class="rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface)] px-1.5 py-0.5 text-[10px] text-[var(--on-surface)] limusc-mono-nums hover:border-[var(--outline)]"
      >
        {t('mini.expand')}
      </button>
    </div>
  </div>

  <div class="flex min-w-0 items-center gap-3 py-2">
    <div class="h-16 w-16 shrink-0 overflow-hidden rounded-[3px] border border-[var(--outline-variant)] bg-[var(--surface-high)]">
      {#if coverUrl}
        <img src={coverUrl} alt={track?.albumTitle ?? t('common.coverArt')} width="64" height="64" class="h-full w-full object-cover" />
      {:else}
        <div class="flex h-full w-full items-center justify-center text-[var(--outline)]">
          <Icon name="disc" size={24} />
        </div>
      {/if}
    </div>

    <div class="min-w-0 flex-1">
      <div class="truncate font-[var(--font-display)] text-[14.5px] font-bold text-[var(--on-surface)]">
        {track?.title ?? t('common.noActiveTrack')}
      </div>
      <div class="truncate text-[12px] text-[var(--on-surface-muted)]">
        {track ? `${track.artistName} · ${track.albumTitle}` : t('mini.subtitle')}
      </div>
      <div class="mt-2 flex items-center gap-2">
        <button
          type="button"
          onclick={() => playbackStore.prev()}
          aria-label={t('player.previous')}
          class="flex h-7 w-7 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]"
        >
          <Icon name="prev" size={12} />
        </button>
        <button
          type="button"
          onclick={() => playbackStore.togglePause()}
          aria-label={isPlaying ? t('player.pause') : t('player.play')}
          class="flex h-7 w-7 items-center justify-center rounded-[4px]"
          style:background-color="var(--accent)"
          style:color="var(--accent-on)"
        >
          <Icon name={isPlaying ? 'pause' : 'play'} size={13} />
        </button>
        <button
          type="button"
          onclick={() => playbackStore.next()}
          aria-label={t('player.next')}
          class="flex h-7 w-7 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)]"
        >
          <Icon name="next" size={12} />
        </button>
        <span class="ml-auto text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
          {formatTimeMs(playbackStore.snapshot.positionMs)} / {formatTimeMs(playbackStore.snapshot.durationMs)}
        </span>
      </div>
    </div>
  </div>

  <div class="flex flex-col gap-1.5">
    <div
      role="slider"
      tabindex="0"
      aria-label={t('player.progressShort')}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(playbackStore.progressPercent)}
      aria-valuetext={t('player.progressValue', { position: formatTimeMs(playbackStore.snapshot.positionMs), duration: formatTimeMs(playbackStore.snapshot.durationMs) })}
      onpointerdown={handleSeekPointerDown}
      onpointermove={handleSeekPointerMove}
      onpointerup={handleSeekPointerUp}
      onpointercancel={handleSeekPointerUp}
      onkeydown={handleSeekKey}
      class="cursor-pointer py-1.5 touch-none"
    >
      <div class="h-1.5 w-full overflow-hidden rounded-[1px] bg-[var(--surface-highest)]">
        <div
          class="h-full"
          style:width="{playbackStore.progressPercent}%"
          style:background-color="var(--accent)"
        ></div>
      </div>
    </div>

    <div class="flex items-center justify-between truncate text-[10.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
      <span class="truncate">
        {playbackStore.nextTrack ? t('player.nextTrack', { title: playbackStore.nextTrack.title }) : t('player.endOfQueue')}
      </span>
      <span class="shrink-0 text-[var(--outline)]">PipeWire</span>
    </div>
  </div>
</div>

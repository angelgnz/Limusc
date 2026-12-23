<script lang="ts">
  import { dragStore } from '../stores/drag.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import { formatTimeMs } from '../utils/format';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte';

  let upNext = $derived(playbackStore.upNext);
  let startOffset = $derived((playbackStore.snapshot.currentIndex ?? -1) + 1);
  let totalQueueLen = $derived(playbackStore.snapshot.queue.length);
  let dropIdx = $derived(dragStore.active && dragStore.overQueue ? dragStore.dropAbsIndex : null);

  function isDraggedItem(absIndex: number): boolean {
    return (
      dragStore.active &&
      dragStore.payload?.kind === 'queue-item' &&
      dragStore.payload.absIndex === absIndex
    );
  }
</script>

{#if uiStore.queueOpen}
  <aside
    id="queue-panel"
    aria-label={t('queue.label')}
    data-queue-dropzone
    class="fixed top-11 right-0 z-40 flex w-[276px] shrink-0 flex-col border-l bg-[var(--surface-dim)] transition-colors lg:static lg:inset-auto lg:z-auto {playbackStore.currentTrack && playbackStore.snapshot.status !== 'stopped'
      ? 'bottom-[64px]'
      : 'bottom-0'} {dragStore.active && dragStore.overQueue
      ? 'border-[var(--accent)]'
      : 'border-[var(--outline-variant)]'}"
  >
    <div class="flex items-center justify-between gap-2 border-b border-[var(--outline-variant)] px-3 py-2.5">
      <div class="min-w-0">
        <h2 class="font-[var(--font-display)] text-[12px] font-semibold text-[var(--on-surface)]">
          {t('queue.title')}
        </h2>
        <div class="text-[10.5px] text-[var(--on-surface-muted)] limusc-mono-nums">
          {t('queue.cacheInfo', { seconds: playbackStore.snapshot.cacheDurationSecs.toFixed(1) })}
        </div>
      </div>
      <div class="flex shrink-0 items-center gap-1">
        {#if upNext.length > 0}
          <button
            type="button"
            onclick={() => {
              void playbackStore.clearUpcoming();
              uiStore.showToast(t('toast.queueCleared'));
            }}
            title={t('queue.clearTooltip')}
            class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-1.5 py-1 text-[10.5px] text-[var(--on-surface-muted)] hover:border-[var(--error)] hover:text-[var(--error)]"
          >
            {t('queue.clear')}
          </button>
        {/if}
        <button
          type="button"
          onclick={() => uiStore.toggleMiniPlayer()}
          title={t('queue.miniTooltip')}
          class="flex items-center gap-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-1.5 py-1 text-[10.5px] text-[var(--on-surface-muted)] limusc-mono-nums hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
        >
          Mini
          <span class="text-[9.5px] opacity-80">^M</span>
        </button>
        <button
          type="button"
          onclick={() => (uiStore.queueOpen = false)}
          aria-label={t('queue.close')}
          title={t('queue.close')}
          class="flex h-6 w-6 items-center justify-center rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] text-[var(--on-surface-muted)] hover:border-[var(--outline)] hover:text-[var(--on-surface)] lg:hidden"
        >
          <Icon name="close" size={12} />
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-y-auto p-2">
      {#if upNext.length === 0}
        <div
          class="rounded-[4px] border border-dashed px-3 py-6 text-center text-[12px] transition-colors {dragStore.active && dragStore.overQueue
            ? 'border-[var(--accent)] bg-[var(--surface-low)] text-[var(--on-surface)]'
            : 'border-[var(--outline-variant)] text-[var(--on-surface-muted)]'}"
        >
          {dragStore.active ? t('queue.dropHere') : t('queue.empty')}
          <div class="mt-1 text-[11px] text-[var(--outline)]">
            {t('queue.emptyHint')}
          </div>
        </div>
      {:else}
        <ul class="flex flex-col gap-0.5">
          {#each upNext as item, i (item.track.ratingKey + '-' + (startOffset + i))}
            <li
              data-queue-abs-index={startOffset + i}
              class="relative {isDraggedItem(startOffset + i) ? 'opacity-40' : ''}"
            >
              {#if dropIdx === startOffset + i}
                <div
                  class="pointer-events-none absolute -top-[1px] right-1 left-1 z-10 h-[2px]"
                  style:background-color="var(--accent)"
                ></div>
              {/if}

              <div class="group flex items-center gap-1 rounded-[4px] border border-transparent px-1 py-1.5 transition-colors hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)]">
                <button
                  type="button"
                  aria-label={t('queue.dragToReorderItem', { title: item.track.title })}
                  title={t('queue.dragToReorder')}
                  onpointerdown={(e) => {
                    e.stopPropagation();
                    dragStore.beginPotentialDrag(
                      e,
                      { kind: 'queue-item', absIndex: startOffset + i, track: item.track },
                      true,
                    );
                  }}
                  class="limusc-drag-handle flex h-7 w-6 shrink-0 items-center justify-center rounded-[3px] text-[var(--outline)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)]"
                >
                  <Icon name="grip" size={12} />
                </button>

                <button
                  type="button"
                  onclick={() => playbackStore.jumpTo(startOffset + i)}
                  class="min-w-0 flex-1 text-left"
                >
                  <div class="flex items-center gap-1.5">
                    <span class="truncate text-[12px] font-medium text-[var(--on-surface)]">
                      {item.track.title}
                    </span>
                    {#if item.prefetched}
                      <span
                        class="inline-block h-1.5 w-1.5 shrink-0 rounded-full"
                        style:background-color="var(--secondary)"
                        title={t('queue.preloaded')}
                      ></span>
                      <span class="sr-only">{t('queue.preloaded')}</span>
                    {/if}
                  </div>
                  <div class="flex items-center gap-1.5 truncate text-[10.5px] text-[var(--on-surface-muted)]">
                    <span class="truncate">{item.track.artistName}</span>
                    <span>·</span>
                    <span class={item.source === 'local' ? 'text-[var(--secondary)]' : 'text-[var(--outline)]'}>
                      {item.source === 'local' ? t('common.local') : item.track.provider === 'jellyfin' ? 'JF' : 'PX'}
                    </span>
                  </div>
                </button>

                <div class="flex shrink-0 items-center gap-0.5">
                  <span class="pr-0.5 text-[10.5px] text-[var(--on-surface-muted)] limusc-mono-nums group-hover:hidden group-focus-within:hidden">
                    {formatTimeMs(item.track.durationMs)}
                  </span>
                  <div class="hidden items-center gap-0.5 group-hover:flex group-focus-within:flex">
                    <button
                      type="button"
                      disabled={i === 0}
                      onclick={() => playbackStore.reorderQueueItem(startOffset + i, startOffset + i - 1)}
                      aria-label={t('queue.moveUpItem', { title: item.track.title })}
                      title={t('queue.moveUp')}
                      class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)] disabled:opacity-30"
                    >
                      <Icon name="arrow-up" size={11} />
                    </button>
                    <button
                      type="button"
                      disabled={i === upNext.length - 1}
                      onclick={() => playbackStore.reorderQueueItem(startOffset + i, startOffset + i + 2)}
                      aria-label={t('queue.moveDownItem', { title: item.track.title })}
                      title={t('queue.moveDown')}
                      class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--surface-high)] hover:text-[var(--on-surface)] disabled:opacity-30"
                    >
                      <Icon name="arrow-down" size={11} />
                    </button>
                    <button
                      type="button"
                      onclick={() => playbackStore.removeQueueItem(startOffset + i)}
                      aria-label={t('queue.removeItem', { title: item.track.title })}
                      title={t('queue.remove')}
                      class="flex h-6 w-6 items-center justify-center rounded-[3px] text-[var(--on-surface-muted)] hover:bg-[var(--error-container)] hover:text-[var(--error)]"
                    >
                      <Icon name="close" size={11} />
                    </button>
                  </div>
                </div>
              </div>
            </li>
          {/each}
        </ul>
        {#if dropIdx === totalQueueLen}
          <div class="mx-1 mt-1 h-[2px]" style:background-color="var(--accent)"></div>
        {/if}
      {/if}
    </div>

    <div class="border-t border-[var(--outline-variant)] px-3 py-2 text-[10.5px] text-[var(--outline)] limusc-mono-nums">
      <div class="flex items-center justify-between">
        <span>{t('queue.engine')}</span>
        <span class="text-[var(--on-surface-muted)]">{playbackStore.snapshot.audioBackend}</span>
      </div>
      <div class="mt-0.5 flex items-center justify-between">
        <span>{t('queue.diskCache')}</span>
        <span class="text-[var(--secondary)]">{t('queue.disabled')}</span>
      </div>
    </div>
  </aside>
{/if}

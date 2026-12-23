<script lang="ts">
  import { playbackStore } from '../stores/playback.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import { formatTimeMs } from '../utils/format';

  let upNext = $derived(playbackStore.upNext);
  let startOffset = $derived((playbackStore.snapshot.currentIndex ?? -1) + 1);
</script>

{#if uiStore.queueOpen}
  <aside class="hidden w-[256px] shrink-0 flex-col border-l border-[var(--outline-variant)] bg-[var(--surface-dim)] lg:flex">
    <div class="flex items-center justify-between border-b border-[var(--outline-variant)] px-3 py-2.5">
      <div class="min-w-0">
        <h2 class="font-[var(--font-display)] text-[12px] font-semibold text-[var(--on-surface)]">
          Siguiente en cola
        </h2>
        <div class="text-[10.5px] text-[var(--on-surface-muted)] tono-mono-nums">
          Gapless Pre-buffer · {playbackStore.snapshot.cacheDurationSecs.toFixed(1)}s RAM
        </div>
      </div>
      <button
        type="button"
        onclick={() => uiStore.toggleMiniPlayer()}
        title="Mini-Player (Ctrl+M)"
        class="flex items-center gap-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-1.5 py-1 text-[10.5px] text-[var(--on-surface-muted)] tono-mono-nums hover:border-[var(--outline)] hover:text-[var(--on-surface)]"
      >
        Mini
        <span class="text-[9.5px] opacity-80">^M</span>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2">
      {#if upNext.length === 0}
        <div class="rounded-[4px] border border-dashed border-[var(--outline-variant)] px-3 py-6 text-center text-[12px] text-[var(--on-surface-muted)]">
          La cola está vacía.
          <div class="mt-1 text-[11px] text-[var(--outline)]">
            Al reproducir un álbum se pre-carga en memoria para transición gapless.
          </div>
        </div>
      {:else}
        <ul class="flex flex-col gap-1">
          {#each upNext as item, i (item.track.ratingKey + '-' + i)}
            {@const absIndex = startOffset + i}
            <li>
              <button
                type="button"
                onclick={() => playbackStore.jumpTo(absIndex)}
                class="flex w-full items-center justify-between gap-2 rounded-[4px] border border-transparent px-2 py-1.5 text-left transition-colors hover:border-[var(--outline-variant)] hover:bg-[var(--surface-low)]"
              >
                <div class="min-w-0 flex-1">
                  <div class="flex items-center gap-1.5">
                    <span class="truncate text-[12px] font-medium text-[var(--on-surface)]">
                      {item.track.title}
                    </span>
                    {#if item.prefetched}
                      <span
                        class="inline-block h-1.5 w-1.5 shrink-0 rounded-full"
                        style:background-color="var(--secondary)"
                        title="Pre-cargada en RAM (libmpv)"
                      ></span>
                    {/if}
                  </div>
                  <div class="flex items-center gap-1.5 truncate text-[10.5px] text-[var(--on-surface-muted)]">
                    <span class="truncate">{item.track.artistName}</span>
                    <span>·</span>
                    <span class={item.source === 'local' ? 'text-[var(--secondary)]' : 'text-[var(--outline)]'}>
                      {item.source === 'local' ? 'Local' : 'Direct'}
                    </span>
                  </div>
                </div>
                <span class="shrink-0 text-[10.5px] text-[var(--on-surface-muted)] tono-mono-nums">
                  {formatTimeMs(item.track.durationMs)}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <div class="border-t border-[var(--outline-variant)] px-3 py-2 text-[10.5px] text-[var(--outline)] tono-mono-nums">
      <div class="flex items-center justify-between">
        <span>Motor</span>
        <span class="text-[var(--on-surface-muted)]">{playbackStore.snapshot.audioBackend}</span>
      </div>
      <div class="mt-0.5 flex items-center justify-between">
        <span>Caché disco audio</span>
        <span class="text-[var(--secondary)]">Desactivada</span>
      </div>
    </div>
  </aside>
{/if}

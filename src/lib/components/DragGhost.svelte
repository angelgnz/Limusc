<script lang="ts">
  import { dragStore } from '../stores/drag.svelte';
  import Icon from './Icon.svelte';
</script>

{#if dragStore.active && dragStore.payload}
  <div
    style:left="{dragStore.pointerX + 14}px"
    style:top="{dragStore.pointerY + 12}px"
    class="pointer-events-none fixed z-[60] flex max-w-[260px] items-center gap-2 rounded-[4px] border bg-[var(--surface-high)] px-2.5 py-1.5 text-[12px] text-[var(--on-surface)]"
    style:border-color={dragStore.overQueue ? 'var(--accent)' : 'var(--outline-variant)'}
  >
    <Icon name="grip" size={12} class="shrink-0 text-[var(--on-surface-muted)]" />
    <span class="shrink-0 rounded-[2px] bg-[var(--surface-dim)] px-1 py-0.5 text-[9.5px] text-[var(--accent)] limusc-mono-nums">
      {dragStore.kindTag}
    </span>
    <span class="truncate font-medium">{dragStore.label}</span>
  </div>
{/if}

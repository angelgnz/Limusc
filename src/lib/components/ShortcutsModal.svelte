<script lang="ts">
  import { t, type MessageKey } from '../i18n/index.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import Icon from './Icon.svelte';

  interface ShortcutEntry {
    keys: string[];
    label: MessageKey;
  }

  interface ShortcutGroup {
    title: MessageKey;
    entries: ShortcutEntry[];
  }

  const groups: ShortcutGroup[] = [
    {
      title: 'shortcuts.groupNavigation',
      entries: [
        { keys: ['hjkl', '↑↓←→'], label: 'shortcuts.move2d' },
        { keys: ['gg', 'Home'], label: 'shortcuts.jumpTop' },
        { keys: ['G', 'End'], label: 'shortcuts.jumpBottom' },
        { keys: ['Enter'], label: 'shortcuts.openOrPlay' },
        { keys: ['Esc', 'Backspace'], label: 'shortcuts.goBack' },
        { keys: ['m'], label: 'shortcuts.contextMenu' },
        { keys: ['d'], label: 'shortcuts.downloadItem' },
      ],
    },
    {
      title: 'shortcuts.groupMenus',
      entries: [
        { keys: ['0', 'g n'], label: 'shortcuts.goNowPlaying' },
        { keys: ['1', 'g l'], label: 'shortcuts.goLibrary' },
        { keys: ['2', 'g a'], label: 'shortcuts.goAlbums' },
        { keys: ['3', 'g r'], label: 'shortcuts.goArtists' },
        { keys: ['4', 'g p'], label: 'shortcuts.goPlaylists' },
        { keys: ['5', 'g d'], label: 'shortcuts.goDownloads' },
        { keys: ['Ctrl+,', 'g s'], label: 'shortcuts.toggleSettings' },
        { keys: ['q'], label: 'shortcuts.toggleQueue' },
        { keys: ['o'], label: 'shortcuts.toggleOffline' },
      ],
    },
    {
      title: 'shortcuts.groupSearch',
      entries: [
        { keys: ['Ctrl+K', '/'], label: 'shortcuts.openSearch' },
        { keys: ['Ctrl+M'], label: 'shortcuts.toggleMini' },
        { keys: ['?'], label: 'shortcuts.toggleHelp' },
      ],
    },
    {
      title: 'shortcuts.groupPlayback',
      entries: [
        { keys: ['Space'], label: 'shortcuts.playPause' },
        { keys: ['n'], label: 'shortcuts.nextTrack' },
        { keys: ['p'], label: 'shortcuts.prevTrack' },
      ],
    },
  ];

  let dialogEl: HTMLDialogElement | undefined = $state();
  let bodyEl: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (!dialogEl) return;
    if (uiStore.shortcutsOpen && !dialogEl.open) {
      if (bodyEl) bodyEl.scrollTop = 0;
      dialogEl.showModal();
      queueMicrotask(() => {
        if (bodyEl) bodyEl.scrollTop = 0;
      });
    } else if (!uiStore.shortcutsOpen && dialogEl.open) {
      dialogEl.close();
    }
  });

  function onClose() {
    if (dialogEl) dialogEl.returnValue = '';
    uiStore.closeShortcuts();
  }

  let pressedOutside = false;
  function isOutside(e: PointerEvent): boolean {
    if (!dialogEl) return false;
    const r = dialogEl.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' || (e.key === '?' && !e.ctrlKey && !e.metaKey && !e.altKey)) {
      e.preventDefault();
      e.stopPropagation();
      dialogEl?.close();
      uiStore.closeShortcuts();
      return;
    }
    if (e.key === 'j' || e.key === 'ArrowDown') {
      e.preventDefault();
      bodyEl?.scrollBy({ top: 64 });
    } else if (e.key === 'k' || e.key === 'ArrowUp') {
      e.preventDefault();
      bodyEl?.scrollBy({ top: -64 });
    }
  }
</script>

<dialog
  bind:this={dialogEl}
  aria-labelledby="shortcuts-heading"
  {...({ closedby: 'any' } as Record<string, string>)}
  onclose={onClose}
  onpointerdown={(e) => {
    pressedOutside = isOutside(e);
  }}
  onpointerup={(e) => {
    if (pressedOutside && isOutside(e) && dialogEl) dialogEl.close();
  }}
  onkeydown={handleKeydown}
  style="inline-size: min(740px, calc(100% - 32px)); max-block-size: min(640px, 88dvb);"
  class="limusc-dialog"
>
  <div class="flex items-center justify-between gap-3 border-b border-[var(--outline-variant)] px-4 py-3">
    <div class="flex min-w-0 items-center gap-2.5">
      <Icon name="keyboard" size={16} class="shrink-0 text-[var(--accent)]" />
      <div class="min-w-0">
        <h2 id="shortcuts-heading" class="truncate font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
          {t('shortcuts.title')}
        </h2>
        <p class="truncate text-[11px] text-[var(--on-surface-muted)]">
          {t('shortcuts.subtitle')}
        </p>
      </div>
    </div>
    <button
      type="button"
      aria-label={t('shortcuts.close')}
      onclick={() => dialogEl?.close()}
      class="limusc-kbd shrink-0 cursor-pointer hover:border-[var(--outline)]"
    >
      Esc
    </button>
  </div>

  <div bind:this={bodyEl} class="max-h-[500px] overflow-y-auto p-3.5">
    <div class="grid gap-3 sm:grid-cols-2">
      {#each groups as group (group.title)}
        <section class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-2.5">
          <h3 class="mb-2 border-b border-[var(--outline-variant)]/60 pb-1.5 font-[var(--font-display)] text-[12px] font-semibold text-[var(--on-surface)]">
            {t(group.title)}
          </h3>
          <ul class="flex flex-col gap-1.5">
            {#each group.entries as entry (entry.label)}
              <li class="flex items-center justify-between gap-2 text-[11.5px]">
                <span class="min-w-0 text-[var(--on-surface-muted)]">{t(entry.label)}</span>
                <span class="flex shrink-0 items-center gap-1">
                  {#each entry.keys as key, i (key)}
                    {#if i > 0}
                      <span class="text-[10px] text-[var(--outline)]">/</span>
                    {/if}
                    <span class="limusc-kbd whitespace-nowrap">{key}</span>
                  {/each}
                </span>
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  </div>

  <div class="flex items-center justify-between border-t border-[var(--outline-variant)] bg-[var(--surface-dim)] px-4 py-2 text-[11px] text-[var(--on-surface-muted)]">
    <span>{t('shortcuts.footerHint')}</span>
  </div>
</dialog>

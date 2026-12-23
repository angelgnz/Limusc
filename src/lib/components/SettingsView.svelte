<script lang="ts">
  import { onMount } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore, type NowPlayingStyle } from '../stores/ui.svelte';
  import type { ColorScheme, CustomThemeColors, ThemeMode } from '../types';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';
  import { i18n, t, LOCALES, type MessageKey } from '../i18n/index.svelte';

  const customPresets: { name: MessageKey; colors: CustomThemeColors }[] = [
    { name: 'settings.presetAmber', colors: { accent: '#E5A855', secondary: '#5DA886', tertiary: '#D98245' } },
    { name: 'settings.presetNord', colors: { accent: '#5FC4E8', secondary: '#7DB889', tertiary: '#E0B56C' } },
    { name: 'settings.presetEmerald', colors: { accent: '#3EC48E', secondary: '#64A8D1', tertiary: '#E0A458' } },
    { name: 'settings.presetCrimson', colors: { accent: '#E85A6B', secondary: '#6DB39A', tertiary: '#E8A85A' } },
    { name: 'settings.presetViolet', colors: { accent: '#A875F5', secondary: '#5ABFA3', tertiary: '#E89B6C' } },
  ];

  const customColorFields: { key: keyof CustomThemeColors; label: MessageKey }[] = [
    { key: 'accent', label: 'settings.colorAccent' },
    { key: 'secondary', label: 'settings.colorSecondary' },
    { key: 'tertiary', label: 'settings.colorTertiary' },
  ];

  let sectionEl: HTMLElement | undefined = $state();

  // Inline Jellyfin connect state
  let jfMethod = $state<'password' | 'quickconnect'>('password');
  let jfUrl = $state(authStore.jellyfinSession?.serverUrl ?? 'http://localhost:8096');
  let jfUser = $state('');
  let jfPass = $state('');

  function isTextEntryFocused(): boolean {
    const el = document.activeElement as HTMLElement | null;
    if (!el) return false;
    if (el.tagName === 'TEXTAREA' || el.tagName === 'SELECT' || el.isContentEditable) return true;
    if (el.tagName === 'INPUT') {
      const type = (el as HTMLInputElement).type;
      return type !== 'color' && type !== 'checkbox' && type !== 'radio' && type !== 'button';
    }
    return false;
  }

  function focusableControls(): HTMLElement[] {
    if (!sectionEl) return [];
    const nodes = Array.from(
      sectionEl.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled), a[href]'),
    );
    return nodes.filter((el) => el.offsetParent !== null);
  }

  onMount(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (uiStore.view !== 'settings') return;
      if (uiStore.commandPaletteOpen || uiStore.shortcutsOpen || uiStore.actionMenu) return;
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (isTextEntryFocused()) return;

      const key = e.key;
      const moveNext = key === 'ArrowDown' || key === 'j' || key === 'ArrowRight' || key === 'l';
      const movePrev = key === 'ArrowUp' || key === 'k' || key === 'ArrowLeft' || key === 'h';
      const moveFirst = key === 'Home';
      const moveLast = key === 'End';
      if (!moveNext && !movePrev && !moveFirst && !moveLast) return;

      const controls = focusableControls();
      if (controls.length === 0) return;

      e.preventDefault();
      const currentIdx = controls.indexOf(document.activeElement as HTMLElement);
      let nextIdx = 0;
      if (moveFirst) {
        nextIdx = 0;
      } else if (moveLast) {
        nextIdx = controls.length - 1;
      } else if (moveNext) {
        nextIdx = currentIdx < 0 ? 0 : (currentIdx + 1) % controls.length;
      } else {
        nextIdx = currentIdx <= 0 ? controls.length - 1 : currentIdx - 1;
      }
      const target = controls[nextIdx];
      target.focus();
      target.scrollIntoView({ block: 'nearest' });
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  });

  async function refreshAllLibraries() {
    await Promise.allSettled([
      libraryStore.loadAlbums(),
      libraryStore.loadArtists(),
      libraryStore.loadPlaylists(),
    ]);
  }

  async function connectPlexInline() {
    const pin = await authStore.startPinLogin();
    if (!pin) return;
    try {
      await openUrl(pin.authUrl);
    } catch {
      window.open(pin.authUrl, '_blank');
    }
    authStore.startPollingPin(async () => {
      await refreshAllLibraries();
      uiStore.showToast(t('toast.plexConnected'));
    });
  }

  async function handleJfPassword(e: SubmitEvent) {
    e.preventDefault();
    const ok = await authStore.loginJellyfinPassword(jfUrl, jfUser, jfPass);
    if (ok) {
      jfPass = '';
      await refreshAllLibraries();
      uiStore.showToast(t('toast.jellyfinConnected'));
    }
  }

  async function handleJfQuickConnect() {
    const init = await authStore.startJellyfinQuickConnect(jfUrl);
    if (!init) return;
    authStore.startPollingJellyfinQuickConnect(jfUrl, async () => {
      await refreshAllLibraries();
      uiStore.showToast(t('toast.jellyfinQuickConnected'));
    });
  }
</script>

<section bind:this={sectionEl} class="flex h-full flex-col overflow-y-auto p-5">
  <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
    {t('settings.title')}
  </h1>

  <div class="mt-5 grid max-w-[780px] gap-4">
    <!-- Keyboard shortcuts guide -->
    <div class="flex flex-wrap items-center justify-between gap-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <div class="min-w-0 flex-1">
        <h2 class="flex items-center gap-2 font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
          <Icon name="keyboard" size={14} class="text-[var(--accent)]" />
          <span>{t('settings.shortcutsSection')}</span>
        </h2>
        <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
          {t('settings.shortcutsHint')}
        </p>
      </div>
      <button
        type="button"
        onclick={() => uiStore.openShortcuts()}
        class="flex shrink-0 items-center gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12px] font-medium text-[var(--on-surface)] transition-colors hover:border-[var(--accent)]"
      >
        <span>{t('settings.openShortcuts')}</span>
        <span class="limusc-kbd">?</span>
      </button>
    </div>

    <!-- Window & system tray -->
    <div class="flex flex-wrap items-center justify-between gap-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <div class="min-w-0 flex-1">
        <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
          {t('settings.traySection')}
        </h2>
        <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
          {t('settings.closeToTrayHint')}
        </p>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={uiStore.closeToTray}
        aria-label={t('settings.closeToTray')}
        onclick={() => void uiStore.setCloseToTray(!uiStore.closeToTray)}
        class="flex shrink-0 items-center gap-2.5 rounded-[4px] border px-3 py-1.5 text-[12px] font-medium transition-colors {uiStore.closeToTray
          ? 'border-[var(--accent)] bg-[var(--accent)] text-[var(--accent-on)]'
          : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)] hover:border-[var(--outline)]'}"
      >
        <span>{t('settings.closeToTray')}</span>
        <span class="limusc-mono-nums text-[10.5px]">{uiStore.closeToTray ? t('common.on') : t('common.off')}</span>
      </button>
    </div>

    <!-- Language -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        {t('settings.language')}
      </h2>
      <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">{t('settings.languageHint')}</p>
      <div class="mt-2.5 inline-flex rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label={t('settings.languageSelector')}>
        {#each LOCALES as loc (loc.id)}
          <button
            type="button"
            lang={loc.id}
            aria-pressed={i18n.locale === loc.id}
            onclick={() => i18n.setLocale(loc.id)}
            class="rounded-[3px] px-3.5 py-1 text-[12px] font-medium transition-colors {i18n.locale === loc.id
              ? 'bg-[var(--accent)] text-[var(--accent-on)]'
              : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
          >
            {loc.label}
          </button>
        {/each}
      </div>
    </div>

    <!-- Themes & Appearance -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        {t('settings.appearanceSection')}
      </h2>

      <!-- General Dark / Light option -->
      <div class="mt-3.5 border-b border-[var(--outline-variant)]/60 pb-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          {t('settings.appearance')}
        </div>
        <div class="mt-2 inline-flex rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label={t('settings.appearance')}>
          {#each [
            { id: 'dark', label: t('settings.dark') },
            { id: 'light', label: t('settings.light') },
          ] as opt (opt.id)}
            <button
              type="button"
              aria-pressed={themeStore.scheme === opt.id}
              onclick={() => themeStore.setScheme(opt.id as ColorScheme)}
              class="rounded-[3px] px-3.5 py-1 text-[12px] font-medium transition-colors {themeStore.scheme === opt.id
                ? 'bg-[var(--accent)] text-[var(--accent-on)]'
                : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
            >
              {opt.label}
            </button>
          {/each}
        </div>
      </div>

      <!-- Now Playing display mode: Cover / Spinning Disc -->
      <div class="mt-3.5 border-b border-[var(--outline-variant)]/60 pb-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          {t('settings.nowPlayingDisplay')}
        </div>
        <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
          {t('settings.nowPlayingDisplayHint')}
        </p>
        <div class="mt-2 inline-flex rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label={t('settings.nowPlayingDisplay')}>
          {#each [
            { id: 'cover', label: t('settings.nowPlayingCover') },
            { id: 'disc', label: t('settings.nowPlayingDisc') },
            { id: 'cassette', label: t('settings.nowPlayingCassette') },
          ] as opt (opt.id)}
            <button
              type="button"
              aria-pressed={uiStore.nowPlayingStyle === opt.id}
              onclick={() => uiStore.setNowPlayingStyle(opt.id as NowPlayingStyle)}
              class="rounded-[3px] px-3.5 py-1 text-[12px] font-medium transition-colors {uiStore.nowPlayingStyle === opt.id
                ? 'bg-[var(--accent)] text-[var(--accent-on)]'
                : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
            >
              {opt.label}
            </button>
          {/each}
        </div>
      </div>

      <!-- Theme selector: Camaleón / Custom -->
      <div class="mt-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          {t('settings.theme')}
        </div>
        <div class="mt-2 flex flex-wrap gap-2" role="group" aria-label={t('settings.themeSelector')}>
          {#each [
            { id: 'chameleon', label: t('settings.chameleon') },
            { id: 'custom', label: t('settings.custom') },
          ] as item (item.id)}
            <button
              type="button"
              aria-pressed={themeStore.mode === item.id}
              onclick={() => themeStore.setMode(item.id as ThemeMode)}
              class="rounded-[4px] border px-3.5 py-1.5 text-[12px] font-medium transition-colors {themeStore.mode === item.id
                ? 'border-[var(--accent)] bg-[var(--accent)] text-[var(--accent-on)]'
                : 'border-[var(--outline-variant)] bg-[var(--surface)] text-[var(--on-surface)] hover:border-[var(--outline)]'}"
            >
              {item.label}
            </button>
          {/each}
        </div>

        {#if themeStore.mode === 'chameleon'}
          <div class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-3 py-2.5">
            <span class="text-[12px] text-[var(--on-surface-muted)]">
              {t('settings.chameleonHint')}
            </span>
            <div class="flex items-center gap-1.5 limusc-mono-nums text-[11px] text-[var(--on-surface-muted)]">
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-1)" title={themeStore.tone1}></span>
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-2)" title={themeStore.tone2}></span>
              <span class="h-3.5 w-3.5 rounded-[2px] border border-[var(--outline-variant)]" style:background-color="var(--tone-3)" title={themeStore.tone3}></span>
            </div>
          </div>
        {:else}
          <div class="mt-3 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-3">
            <div class="grid gap-3 sm:grid-cols-3">
              {#each customColorFields as field (field.key)}
                <label class="flex items-center justify-between gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2.5 py-2 text-[12px]">
                  <span class="min-w-0 truncate">
                    <span class="block text-[11px] text-[var(--on-surface-muted)]">{t(field.label)}</span>
                    <span class="block text-[11.5px] text-[var(--on-surface)] limusc-mono-nums uppercase">
                      {themeStore.customColors[field.key]}
                    </span>
                  </span>
                  <input
                    type="color"
                    value={themeStore.customColors[field.key]}
                    oninput={(e) => themeStore.setCustomColor(field.key, (e.currentTarget as HTMLInputElement).value)}
                    class="h-7 w-9 shrink-0 cursor-pointer rounded-[2px] border border-[var(--outline-variant)] bg-transparent p-0"
                  />
                </label>
              {/each}
            </div>

            <div class="mt-3 flex flex-wrap items-center gap-1.5">
              <span class="mr-1 text-[11px] text-[var(--on-surface-muted)]">{t('settings.presets')}</span>
              {#each customPresets as preset (preset.name)}
                <button
                  type="button"
                  onclick={() => themeStore.applyCustomPreset(preset.colors)}
                  class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)] hover:border-[var(--outline)]"
                >
                  <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color={preset.colors.accent}></span>
                  {t(preset.name)}
                </button>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>

    <!-- Servers & Providers (Plex + Jellyfin simultaneously) -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        {t('settings.serversSection')}
      </h2>
      <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
        {t('settings.serversHint')}
      </p>

      {#if authStore.error}
        <div role="alert" class="mt-3 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)] px-3 py-2 text-[12px] text-[var(--on-surface)]">
          {authStore.error}
        </div>
      {/if}

      <div class="mt-3 grid gap-3 md:grid-cols-2">
        <!-- Plex card -->
        <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-3">
          <div class="flex items-center justify-between">
            <span class="font-[var(--font-display)] text-[13px] font-semibold text-[var(--on-surface)]">Plex</span>
            <span class="rounded-[3px] px-1.5 py-0.5 text-[10.5px] limusc-mono-nums {authStore.hasPlex ? 'bg-[var(--secondary-container)] text-[var(--on-secondary-container)]' : 'bg-[var(--surface-high)] text-[var(--on-surface-muted)]'}">
              {authStore.hasPlex ? t('common.connected') : t('common.disconnected')}
            </span>
          </div>

          {#if authStore.hasPlex}
            <div class="mt-2 text-[12px] text-[var(--on-surface-muted)]">
              {t('settings.server')} <span class="text-[var(--on-surface)]">{authStore.session?.activeServer?.name}</span>
            </div>
            <div class="mt-3 flex flex-wrap gap-2">
              <button
                type="button"
                onclick={async () => {
                  await authStore.discoverServers();
                  await refreshAllLibraries();
                }}
                class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
              >
                <Icon name="refresh" size={12} />
                {t('settings.rediscover')}
              </button>
              <button
                type="button"
                onclick={async () => {
                  await authStore.logout();
                  await refreshAllLibraries();
                }}
                class="flex items-center gap-1.5 rounded-[4px] border border-[var(--error-container)] bg-[var(--error-container)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
              >
                <Icon name="log-out" size={12} />
                {t('settings.disconnect')}
              </button>
            </div>
          {:else if authStore.pinAuth}
            <div class="mt-2.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-2.5 text-center">
              <div class="text-[10.5px] text-[var(--on-surface-muted)]">{t('settings.plexPin')}</div>
              <div class="mt-0.5 font-[var(--font-mono)] text-[20px] font-medium tracking-[0.14em] text-[var(--on-surface)]">
                {authStore.pinAuth.code}
              </div>
              <button
                type="button"
                onclick={() => {
                  authStore.stopPolling();
                  authStore.pinAuth = null;
                }}
                class="mt-2 text-[11px] text-[var(--on-surface-muted)] hover:underline"
              >
                {t('common.cancel')}
              </button>
            </div>
          {:else}
            <button
              type="button"
              onclick={connectPlexInline}
              class="mt-3 flex w-full items-center justify-center gap-1.5 rounded-[4px] px-3 py-1.5 text-[12px] font-semibold"
              style:background-color="var(--accent)"
              style:color="var(--accent-on)"
            >
              <Icon name="server" size={13} />
              {t('settings.connectPlex')}
            </button>
          {/if}
        </div>

        <!-- Jellyfin card -->
        <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-3">
          <div class="flex items-center justify-between">
            <span class="font-[var(--font-display)] text-[13px] font-semibold text-[var(--on-surface)]">Jellyfin</span>
            <span class="rounded-[3px] px-1.5 py-0.5 text-[10.5px] limusc-mono-nums {authStore.hasJellyfin ? 'bg-[var(--secondary-container)] text-[var(--on-secondary-container)]' : 'bg-[var(--surface-high)] text-[var(--on-surface-muted)]'}">
              {authStore.hasJellyfin ? t('common.connected') : t('common.disconnected')}
            </span>
          </div>

          {#if authStore.hasJellyfin}
            <div class="mt-2 text-[12px] text-[var(--on-surface-muted)]">
              {t('settings.server')} <span class="text-[var(--on-surface)]">{authStore.jellyfinSession?.serverName}</span>
            </div>
            <div class="mt-0.5 text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
              {authStore.jellyfinSession?.username} · {authStore.jellyfinSession?.serverUrl}
            </div>
            <div class="mt-3 flex flex-wrap gap-2">
              <button
                type="button"
                onclick={() => refreshAllLibraries()}
                class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
              >
                <Icon name="refresh" size={12} />
                {t('settings.sync')}
              </button>
              <button
                type="button"
                onclick={async () => {
                  await authStore.logoutJellyfin();
                  await refreshAllLibraries();
                }}
                class="flex items-center gap-1.5 rounded-[4px] border border-[var(--error-container)] bg-[var(--error-container)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
              >
                <Icon name="log-out" size={12} />
                {t('settings.disconnect')}
              </button>
            </div>
          {:else}
            <div class="mt-2.5 flex flex-col gap-2">
              <div class="flex flex-col gap-1">
                <label for="jf-settings-url" class="text-[11px] font-medium text-[var(--on-surface-muted)]">
                  {t('common.serverUrl')}
                </label>
                <input
                  id="jf-settings-url"
                  type="url"
                  bind:value={jfUrl}
                  placeholder={t('common.serverUrlPlaceholder')}
                  class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)] limusc-mono-nums"
                />
              </div>
              <div class="flex gap-1 text-[11px]" role="group" aria-label={t('settings.jellyfinLoginMethod')}>
                <button
                  type="button"
                  aria-pressed={jfMethod === 'password'}
                  onclick={() => (jfMethod = 'password')}
                  class="flex-1 rounded-[3px] border px-2 py-0.5 {jfMethod === 'password' ? 'border-[var(--accent)] text-[var(--on-surface)]' : 'border-[var(--outline-variant)] text-[var(--on-surface-muted)]'}"
                >
                  {t('common.password')}
                </button>
                <button
                  type="button"
                  aria-pressed={jfMethod === 'quickconnect'}
                  onclick={() => (jfMethod = 'quickconnect')}
                  class="flex-1 rounded-[3px] border px-2 py-0.5 {jfMethod === 'quickconnect' ? 'border-[var(--accent)] text-[var(--on-surface)]' : 'border-[var(--outline-variant)] text-[var(--on-surface-muted)]'}"
                >
                  Quick Connect
                </button>
              </div>
              {#if jfMethod === 'password'}
                <form onsubmit={handleJfPassword} class="flex flex-col gap-1.5">
                  <div class="flex flex-col gap-1">
                    <label for="jf-settings-user" class="text-[11px] font-medium text-[var(--on-surface-muted)]">
                      {t('common.username')}
                    </label>
                    <input
                      id="jf-settings-user"
                      type="text"
                      bind:value={jfUser}
                      required
                      placeholder={t('common.username')}
                      class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)]"
                    />
                  </div>
                  <div class="flex flex-col gap-1">
                    <label for="jf-settings-pass" class="text-[11px] font-medium text-[var(--on-surface-muted)]">
                      {t('common.password')}
                    </label>
                    <input
                      id="jf-settings-pass"
                      type="password"
                      bind:value={jfPass}
                      placeholder={t('common.password')}
                      class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)]"
                    />
                  </div>
                  <button
                    type="submit"
                    disabled={authStore.loading}
                    class="rounded-[4px] px-3 py-1.5 text-[12px] font-semibold"
                    style:background-color="var(--accent)"
                    style:color="var(--accent-on)"
                  >
                    {t('settings.connectJellyfin')}
                  </button>
                </form>
              {:else if authStore.jellyfinQuickConnect}
                <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-2 text-center">
                  <div class="text-[10px] text-[var(--on-surface-muted)]">{t('settings.qcCode')}</div>
                  <div class="font-[var(--font-mono)] text-[18px] tracking-[0.14em] text-[var(--on-surface)]">
                    {authStore.jellyfinQuickConnect.code}
                  </div>
                  <button
                    type="button"
                    onclick={() => {
                      authStore.stopJellyfinPolling();
                      authStore.jellyfinQuickConnect = null;
                    }}
                    class="mt-1 text-[10.5px] text-[var(--on-surface-muted)] hover:underline"
                  >
                    {t('common.cancel')}
                  </button>
                </div>
              {:else}
                <button
                  type="button"
                  onclick={handleJfQuickConnect}
                  disabled={authStore.loading}
                  class="rounded-[4px] px-3 py-1.5 text-[12px] font-semibold"
                  style:background-color="var(--accent)"
                  style:color="var(--accent-on)"
                >
                  {t('auth.qcGenerate')}
                </button>
              {/if}
            </div>
          {/if}
        </div>
      </div>
    </div>

    <!-- Audio & Downloads -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        {t('settings.audioSection')}
      </h2>
      <div class="mt-3 grid gap-2 text-[12px] limusc-mono-nums">
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">{t('settings.audioBackend')}</span>
          <span class="text-[var(--on-surface)]">{playbackStore.snapshot.audioBackend}</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">{t('settings.nativeOutput')}</span>
          <span class="text-[var(--secondary)]">{playbackStore.snapshot.outputDriver} · {t('settings.gaplessRam')}</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">{t('settings.diskCache')}</span>
          <span class="text-[var(--secondary)]">{t('settings.diskCacheOff')}</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">{t('settings.downloadsDir')}</span>
          <span class="truncate pl-4 text-[var(--on-surface)]">{downloadsStore.diskUsage.downloadsDir || '~/.local/share/limusc/downloads'}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-[var(--on-surface-muted)]">{t('settings.totalUsage')}</span>
          <span class="text-[var(--on-surface)]">
            {t('common.tracks', { count: downloadsStore.diskUsage.trackCount })} · {formatBytes(downloadsStore.diskUsage.totalBytes)}
          </span>
        </div>
      </div>
    </div>
  </div>
</section>

<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '../i18n/index.svelte';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import type { MediaProvider } from '../types';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  interface Props {
    onReady: () => void;
  }

  let { onReady }: Props = $props();

  let tab = $state<MediaProvider>('plex');
  let jfMethod = $state<'password' | 'quickconnect'>('password');
  let jfUrl = $state('http://localhost:8096');
  let jfUser = $state('');
  let jfPass = $state('');

  async function startPlexLogin() {
    const pin = await authStore.startPinLogin();
    if (!pin) return;
    try {
      await openUrl(pin.authUrl);
    } catch {
      window.open(pin.authUrl, '_blank');
    }
    authStore.startPollingPin(() => {
      if (authStore.hasAnyServer) {
        onReady();
      }
    });
  }

  async function selectPlexServer(serverId: string) {
    await authStore.selectServer(serverId);
    if (authStore.hasAnyServer) {
      onReady();
    }
  }

  async function handleJfProbe() {
    await authStore.probeJellyfin(jfUrl);
  }

  async function handleJfPasswordLogin(e: SubmitEvent) {
    e.preventDefault();
    const ok = await authStore.loginJellyfinPassword(jfUrl, jfUser, jfPass);
    if (ok) {
      jfPass = '';
      onReady();
    }
  }

  async function handleJfQuickConnect() {
    const init = await authStore.startJellyfinQuickConnect(jfUrl);
    if (!init) return;
    authStore.startPollingJellyfinQuickConnect(jfUrl, () => {
      onReady();
    });
  }

  async function enterOffline() {
    await authStore.toggleOfflineOnly(true);
    await libraryStore.loadAlbums();
    onReady();
  }
</script>

<div class="flex h-full flex-col items-center justify-center bg-[var(--bg)] p-6">
  <div class="w-full max-w-[480px] rounded-[6px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-6">
    <div class="flex items-center gap-2.5">
      <Logo size={22} class="shrink-0 text-[var(--accent)]" />
      <h1 class="font-[var(--font-display)] text-[20px] font-bold tracking-[0.04em] text-[var(--on-surface)]">
        LIMUSC
      </h1>
      <span class="text-[11px] text-[var(--outline)] limusc-mono-nums">Plex · Jellyfin · Gapless</span>
    </div>

    <p class="mt-2 text-[13px] text-[var(--on-surface-muted)]">
      {t('auth.tagline')}
    </p>

    <!-- Provider Tabs -->
    <div class="mt-4 grid grid-cols-2 gap-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label={t('auth.provider')}>
      <button
        type="button"
        aria-pressed={tab === 'plex'}
        onclick={() => {
          tab = 'plex';
          authStore.error = null;
        }}
        class="rounded-[3px] px-3 py-1.5 text-[12.5px] font-semibold transition-colors {tab === 'plex'
          ? 'bg-[var(--accent)] text-[var(--accent-on)]'
          : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
      >
        Plex
      </button>
      <button
        type="button"
        aria-pressed={tab === 'jellyfin'}
        onclick={() => {
          tab = 'jellyfin';
          authStore.error = null;
        }}
        class="rounded-[3px] px-3 py-1.5 text-[12.5px] font-semibold transition-colors {tab === 'jellyfin'
          ? 'bg-[var(--accent)] text-[var(--accent-on)]'
          : 'text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]'}"
      >
        Jellyfin
      </button>
    </div>

    {#if authStore.error}
      <div role="alert" class="mt-4 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)] px-3 py-2 text-[12px] text-[var(--on-surface)]">
        {authStore.error}
      </div>
    {/if}

    {#if tab === 'plex'}
      {#if !authStore.isAuthenticated}
        <div class="mt-4 flex flex-col gap-3">
          {#if authStore.pinAuth}
            <div aria-live="polite" class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-4 text-center">
              <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
                {t('auth.plexAuthorize')}
              </div>
              <div class="mt-1.5 font-[var(--font-mono)] text-[26px] font-medium tracking-[0.18em] text-[var(--on-surface)]">
                {authStore.pinAuth.code}
              </div>
              <div class="mt-2 text-[11.5px] text-[var(--on-surface-muted)]">
                {t('auth.plexWaiting')}
              </div>
              <div class="mt-3 flex justify-center gap-2">
                <button
                  type="button"
                  onclick={() => openUrl(authStore.pinAuth!.authUrl)}
                  class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
                >
                  {t('auth.reopenBrowser')}
                </button>
                <button
                  type="button"
                  onclick={() => {
                    authStore.stopPolling();
                    authStore.pinAuth = null;
                  }}
                  class="rounded-[4px] border border-transparent px-2.5 py-1 text-[11.5px] text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]"
                >
                  {t('common.cancel')}
                </button>
              </div>
            </div>
          {:else}
            <button
              type="button"
              onclick={startPlexLogin}
              disabled={authStore.loading}
              class="flex items-center justify-center gap-2 rounded-[4px] px-4 py-2 text-[13px] font-semibold"
              style:background-color="var(--accent)"
              style:color="var(--accent-on)"
            >
              <Icon name="server" size={14} />
              {authStore.loading ? t('auth.requestingPin') : t('auth.signInPlex')}
            </button>
          {/if}
        </div>
      {:else}
        <div class="mt-4 flex flex-col gap-3">
          <div class="flex items-center justify-between text-[12px]">
            <span class="text-[var(--on-surface-muted)]">
              {t('auth.session')} <span class="text-[var(--on-surface)]">{authStore.session?.username ?? t('auth.plexUserFallback')}</span>
            </span>
            <button
              type="button"
              onclick={() => authStore.discoverServers()}
              class="flex items-center gap-1 text-[11.5px] text-[var(--accent)] hover:underline"
            >
              <Icon name="refresh" size={12} />
              {t('auth.searchServers')}
            </button>
          </div>

          {#if authStore.servers.length === 0}
            <button
              type="button"
              onclick={() => authStore.discoverServers()}
              disabled={authStore.loading}
              class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-2 text-[12.5px] text-[var(--on-surface)]"
            >
              {authStore.loading ? t('auth.searchingServers') : t('auth.discoverServers')}
            </button>
          {:else}
            <ul class="flex flex-col gap-1.5">
              {#each authStore.servers as srv (srv.clientIdentifier)}
                <li>
                  <button
                    type="button"
                    onclick={() => selectPlexServer(srv.clientIdentifier)}
                    class="flex w-full items-center justify-between rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-2.5 text-left hover:border-[var(--accent)]"
                  >
                    <div>
                      <div class="text-[13px] font-medium text-[var(--on-surface)]">{srv.name}</div>
                      <div class="text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
                        {srv.isLocal ? t('auth.serverLocal') : srv.isRelay ? t('auth.serverRelay') : t('auth.serverRemote')}
                      </div>
                    </div>
                    <span class="text-[11px] text-[var(--secondary)] limusc-mono-nums">
                      {t('auth.connect')}
                    </span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    {:else}
      <!-- Jellyfin Auth -->
      <div class="mt-4 flex flex-col gap-3">
        <div class="flex flex-col gap-1">
          <label for="jf-auth-url" class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
            {t('common.serverUrl')}
          </label>
          <div class="flex gap-2">
            <input
              id="jf-auth-url"
              type="url"
              bind:value={jfUrl}
              placeholder={t('common.serverUrlPlaceholder')}
              class="min-w-0 flex-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-2.5 py-1.5 text-[12.5px] text-[var(--on-surface)] limusc-mono-nums"
            />
            <button
              type="button"
              onclick={handleJfProbe}
              disabled={authStore.loading}
              class="shrink-0 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12px] text-[var(--on-surface)] hover:border-[var(--outline)]"
            >
              {t('auth.verify')}
            </button>
          </div>
        </div>

        {#if authStore.jellyfinInfo}
          <div class="flex items-center justify-between rounded-[4px] border border-[var(--secondary-container)] bg-[var(--secondary-container)]/50 px-2.5 py-1.5 text-[11.5px] text-[var(--on-surface)] limusc-mono-nums">
            <span>{authStore.jellyfinInfo.serverName} {authStore.jellyfinInfo.version ? `v${authStore.jellyfinInfo.version}` : ''}</span>
            <span class="text-[var(--secondary)]">
              {authStore.jellyfinInfo.quickConnectEnabled ? t('auth.qcOk') : t('auth.online')}
            </span>
          </div>
        {/if}

        <div class="flex gap-1 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5 text-[11.5px]" role="group" aria-label={t('auth.loginMethod')}>
          <button
            type="button"
            aria-pressed={jfMethod === 'password'}
            onclick={() => {
              jfMethod = 'password';
              authStore.stopJellyfinPolling();
              authStore.jellyfinQuickConnect = null;
            }}
            class="flex-1 rounded-[3px] px-2 py-1 font-medium {jfMethod === 'password'
              ? 'bg-[var(--surface-high)] text-[var(--on-surface)]'
              : 'text-[var(--on-surface-muted)]'}"
          >
            {t('auth.userAndPassword')}
          </button>
          <button
            type="button"
            aria-pressed={jfMethod === 'quickconnect'}
            onclick={() => (jfMethod = 'quickconnect')}
            class="flex-1 rounded-[3px] px-2 py-1 font-medium {jfMethod === 'quickconnect'
              ? 'bg-[var(--surface-high)] text-[var(--on-surface)]'
              : 'text-[var(--on-surface-muted)]'}"
          >
            Quick Connect
          </button>
        </div>

        {#if jfMethod === 'password'}
          <form onsubmit={handleJfPasswordLogin} class="flex flex-col gap-2.5">
            <div class="flex flex-col gap-1">
              <label for="jf-auth-user" class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
                {t('common.username')}
              </label>
              <input
                id="jf-auth-user"
                type="text"
                bind:value={jfUser}
                required
                placeholder={t('common.username')}
                autocomplete="username"
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-2.5 py-1.5 text-[12.5px] text-[var(--on-surface)]"
              />
            </div>
            <div class="flex flex-col gap-1">
              <label for="jf-auth-pass" class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
                {t('common.password')}
              </label>
              <input
                id="jf-auth-pass"
                type="password"
                bind:value={jfPass}
                placeholder={t('common.password')}
                autocomplete="current-password"
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] px-2.5 py-1.5 text-[12.5px] text-[var(--on-surface)]"
              />
            </div>
            <button
              type="submit"
              disabled={authStore.loading}
              class="flex items-center justify-center gap-2 rounded-[4px] px-4 py-2 text-[13px] font-semibold"
              style:background-color="var(--accent)"
              style:color="var(--accent-on)"
            >
              <Icon name="server" size={14} />
              {authStore.loading ? t('auth.connecting') : t('auth.connectJellyfin')}
            </button>
          </form>
        {:else if authStore.jellyfinQuickConnect}
          <div aria-live="polite" class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-4 text-center">
            <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
              {t('auth.qcEnterCode')}
            </div>
            <div class="mt-1.5 font-[var(--font-mono)] text-[26px] font-medium tracking-[0.18em] text-[var(--on-surface)]">
              {authStore.jellyfinQuickConnect.code}
            </div>
            <div class="mt-2 text-[11.5px] text-[var(--on-surface-muted)]">
              {t('auth.qcWaiting')}
            </div>
            <button
              type="button"
              onclick={() => {
                authStore.stopJellyfinPolling();
                authStore.jellyfinQuickConnect = null;
              }}
              class="mt-3 rounded-[4px] border border-[var(--outline-variant)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]"
            >
              {t('common.cancel')}
            </button>
          </div>
        {:else}
          <button
            type="button"
            onclick={handleJfQuickConnect}
            disabled={authStore.loading}
            class="flex items-center justify-center gap-2 rounded-[4px] px-4 py-2 text-[13px] font-semibold"
            style:background-color="var(--accent)"
            style:color="var(--accent-on)"
          >
            <Icon name="server" size={14} />
            {authStore.loading ? t('auth.qcGenerating') : t('auth.qcGenerate')}
          </button>
        {/if}
      </div>
    {/if}

    {#if downloadsStore.diskUsage.trackCount > 0}
      <div class="mt-5 border-t border-[var(--outline-variant)] pt-4">
        <button
          type="button"
          onclick={enterOffline}
          class="flex w-full items-center justify-center gap-2 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-1.5 text-[12px] text-[var(--on-surface)] hover:border-[var(--secondary)]"
        >
          <Icon name="wifi-off" size={13} class="text-[var(--secondary)]" />
          {t('auth.enterOffline', { tracks: t('auth.localTracks', { count: downloadsStore.diskUsage.trackCount }) })}
        </button>
      </div>
    {/if}
  </div>
</div>

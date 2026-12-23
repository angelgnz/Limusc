<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    onReady: () => void;
  }

  let { onReady }: Props = $props();

  async function startLogin() {
    const pin = await authStore.startPinLogin();
    if (!pin) return;
    try {
      await openUrl(pin.authUrl);
    } catch {
      window.open(pin.authUrl, '_blank');
    }
    authStore.startPollingPin(() => {
      if (authStore.hasActiveServer) {
        onReady();
      }
    });
  }

  async function selectServer(serverId: string) {
    await authStore.selectServer(serverId);
    if (authStore.hasActiveServer) {
      onReady();
    }
  }

  async function enterOffline() {
    await authStore.toggleOfflineOnly(true);
    await libraryStore.loadAlbums();
    onReady();
  }
</script>

<div class="flex h-full flex-col items-center justify-center bg-[var(--bg)] p-6">
  <div class="w-full max-w-[460px] rounded-[6px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-6">
    <div class="flex items-center gap-2.5">
      <span class="h-3 w-3 rounded-[2px]" style:background-color="var(--accent)"></span>
      <h1 class="font-[var(--font-display)] text-[20px] font-bold tracking-[0.04em] text-[var(--on-surface)]">
        LIMUSC
      </h1>
      <span class="text-[11px] text-[var(--outline)] limusc-mono-nums">Plex · Gapless · Linux</span>
    </div>

    <p class="mt-2 text-[13px] text-[var(--on-surface-muted)]">
      Cliente ligero con reproducción directa sobre PipeWire (libmpv) y control manual de descargas locales.
    </p>

    {#if authStore.error}
      <div class="mt-4 rounded-[4px] border border-[var(--error)] bg-[var(--error-container)] px-3 py-2 text-[12px] text-[var(--on-surface)]">
        {authStore.error}
      </div>
    {/if}

    {#if !authStore.isAuthenticated}
      <div class="mt-5 flex flex-col gap-3">
        {#if authStore.pinAuth}
          <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-4 text-center">
            <div class="text-[11px] tracking-[0.06em] text-[var(--on-surface-muted)] uppercase">
              Autoriza en plex.tv
            </div>
            <div class="mt-1.5 font-[var(--font-mono)] text-[26px] font-medium tracking-[0.18em] text-[var(--on-surface)]">
              {authStore.pinAuth.code}
            </div>
            <div class="mt-2 text-[11.5px] text-[var(--on-surface-muted)]">
              Esperando confirmación de OAuth en tu navegador...
            </div>
            <div class="mt-3 flex justify-center gap-2">
              <button
                type="button"
                onclick={() => openUrl(authStore.pinAuth!.authUrl)}
                class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-high)] px-2.5 py-1 text-[11.5px] text-[var(--on-surface)]"
              >
                Abrir navegador otra vez
              </button>
              <button
                type="button"
                onclick={() => {
                  authStore.stopPolling();
                  authStore.pinAuth = null;
                }}
                class="rounded-[4px] border border-transparent px-2.5 py-1 text-[11.5px] text-[var(--on-surface-muted)] hover:text-[var(--on-surface)]"
              >
                Cancelar
              </button>
            </div>
          </div>
        {:else}
          <button
            type="button"
            onclick={startLogin}
            disabled={authStore.loading}
            class="flex items-center justify-center gap-2 rounded-[4px] px-4 py-2 text-[13px] font-semibold"
            style:background-color="var(--accent)"
            style:color="var(--accent-on)"
          >
            <Icon name="server" size={14} />
            {authStore.loading ? 'Solicitando PIN...' : 'Iniciar sesión con Plex (PIN/OAuth)'}
          </button>
        {/if}
      </div>
    {:else}
      <div class="mt-5 flex flex-col gap-3">
        <div class="flex items-center justify-between text-[12px]">
          <span class="text-[var(--on-surface-muted)]">
            Sesión: <span class="text-[var(--on-surface)]">{authStore.session?.username ?? 'Plex User'}</span>
          </span>
          <button
            type="button"
            onclick={() => authStore.discoverServers()}
            class="flex items-center gap-1 text-[11.5px] text-[var(--accent)] hover:underline"
          >
            <Icon name="refresh" size={12} />
            Buscar servidores
          </button>
        </div>

        {#if authStore.servers.length === 0}
          <button
            type="button"
            onclick={() => authStore.discoverServers()}
            disabled={authStore.loading}
            class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-2 text-[12.5px] text-[var(--on-surface)]"
          >
            {authStore.loading ? 'Buscando servidores Plex...' : 'Descubrir servidores Plex'}
          </button>
        {:else}
          <ul class="flex flex-col gap-1.5">
            {#each authStore.servers as srv (srv.clientIdentifier)}
              <li>
                <button
                  type="button"
                  onclick={() => selectServer(srv.clientIdentifier)}
                  class="flex w-full items-center justify-between rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] px-3 py-2.5 text-left hover:border-[var(--accent)]"
                >
                  <div>
                    <div class="text-[13px] font-medium text-[var(--on-surface)]">{srv.name}</div>
                    <div class="text-[11px] text-[var(--on-surface-muted)] limusc-mono-nums">
                      {srv.isLocal ? 'Conexión local prioritaria' : srv.isRelay ? 'Relay remoto' : 'Remoto directo'}
                    </div>
                  </div>
                  <span class="text-[11px] text-[var(--secondary)] limusc-mono-nums">
                    Conectar
                  </span>
                </button>
              </li>
            {/each}
          </ul>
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
          Entrar en modo Solo Offline ({downloadsStore.diskUsage.trackCount} pistas locales)
        </button>
      </div>
    {/if}
  </div>
</div>

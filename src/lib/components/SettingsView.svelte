<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { authStore } from '../stores/auth.svelte';
  import { downloadsStore } from '../stores/downloads.svelte';
  import { libraryStore } from '../stores/library.svelte';
  import { playbackStore } from '../stores/playback.svelte';
  import { themeStore } from '../stores/theme.svelte';
  import { uiStore } from '../stores/ui.svelte';
  import type { ColorScheme, CustomThemeColors, ThemeMode } from '../types';
  import { formatBytes } from '../utils/format';
  import Icon from './Icon.svelte';

  let customPresets: { name: string; colors: CustomThemeColors }[] = [
    { name: 'Ámbar', colors: { accent: '#E5A855', secondary: '#5DA886', tertiary: '#D98245' } },
    { name: 'Nord Cian', colors: { accent: '#5FC4E8', secondary: '#7DB889', tertiary: '#E0B56C' } },
    { name: 'Esmeralda', colors: { accent: '#3EC48E', secondary: '#64A8D1', tertiary: '#E0A458' } },
    { name: 'Carmesí', colors: { accent: '#E85A6B', secondary: '#6DB39A', tertiary: '#E8A85A' } },
    { name: 'Violeta', colors: { accent: '#A875F5', secondary: '#5ABFA3', tertiary: '#E89B6C' } },
  ];

  const customColorFields: { key: keyof CustomThemeColors; label: string }[] = [
    { key: 'accent', label: 'Acento principal' },
    { key: 'secondary', label: 'Secundario (Local)' },
    { key: 'tertiary', label: 'Terciario (Descarga)' },
  ];

  // Inline Jellyfin connect state
  let jfMethod = $state<'password' | 'quickconnect'>('password');
  let jfUrl = $state(authStore.jellyfinSession?.serverUrl ?? 'http://localhost:8096');
  let jfUser = $state('');
  let jfPass = $state('');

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
      uiStore.showToast('Plex conectado');
    });
  }

  async function handleJfPassword(e: SubmitEvent) {
    e.preventDefault();
    const ok = await authStore.loginJellyfinPassword(jfUrl, jfUser, jfPass);
    if (ok) {
      jfPass = '';
      await refreshAllLibraries();
      uiStore.showToast('Jellyfin conectado');
    }
  }

  async function handleJfQuickConnect() {
    const init = await authStore.startJellyfinQuickConnect(jfUrl);
    if (!init) return;
    authStore.startPollingJellyfinQuickConnect(jfUrl, async () => {
      await refreshAllLibraries();
      uiStore.showToast('Jellyfin conectado vía Quick Connect');
    });
  }
</script>

<section class="flex h-full flex-col overflow-y-auto p-5">
  <h1 class="font-[var(--font-display)] text-[22px] font-bold tracking-[-0.02em] text-[var(--on-surface)]">
    Ajustes
  </h1>

  <div class="mt-5 grid max-w-[780px] gap-4">
    <!-- Themes & Appearance -->
    <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] p-4">
      <h2 class="font-[var(--font-display)] text-[14px] font-semibold text-[var(--on-surface)]">
        Temas y apariencia
      </h2>

      <!-- General Dark / Light option -->
      <div class="mt-3.5 border-b border-[var(--outline-variant)]/60 pb-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          Apariencia general
        </div>
        <div class="mt-2 inline-flex rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-0.5" role="group" aria-label="Apariencia general">
          {#each [
            { id: 'dark', label: 'Dark' },
            { id: 'light', label: 'Light' },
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

      <!-- Theme selector: Camaleón / Custom -->
      <div class="mt-3.5">
        <div class="text-[11.5px] font-medium text-[var(--on-surface-muted)]">
          Tema
        </div>
        <div class="mt-2 flex flex-wrap gap-2" role="group" aria-label="Selector de tema">
          {#each [
            { id: 'chameleon', label: 'Camaleón' },
            { id: 'custom', label: 'Custom' },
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
              Extrae colores saturados en tiempo real de la carátula en reproducción.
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
                    <span class="block text-[11px] text-[var(--on-surface-muted)]">{field.label}</span>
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
              <span class="mr-1 text-[11px] text-[var(--on-surface-muted)]">Presets:</span>
              {#each customPresets as preset (preset.name)}
                <button
                  type="button"
                  onclick={() => themeStore.applyCustomPreset(preset.colors)}
                  class="flex items-center gap-1.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)] hover:border-[var(--outline)]"
                >
                  <span class="h-2.5 w-2.5 rounded-[1px]" style:background-color={preset.colors.accent}></span>
                  {preset.name}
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
        Servidores y fuentes (Plex + Jellyfin)
      </h2>
      <p class="mt-1 text-[12px] text-[var(--on-surface-muted)]">
        Ambos servicios pueden permanecer conectados al mismo tiempo y mezclarse en la misma cola gapless.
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
              {authStore.hasPlex ? 'Conectado' : 'Desconectado'}
            </span>
          </div>

          {#if authStore.hasPlex}
            <div class="mt-2 text-[12px] text-[var(--on-surface-muted)]">
              Servidor: <span class="text-[var(--on-surface)]">{authStore.session?.activeServer?.name}</span>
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
                Redescubrir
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
                Desconectar
              </button>
            </div>
          {:else if authStore.pinAuth}
            <div class="mt-2.5 rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-2.5 text-center">
              <div class="text-[10.5px] text-[var(--on-surface-muted)]">Código PIN plex.tv</div>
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
                Cancelar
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
              Conectar Plex (PIN/OAuth)
            </button>
          {/if}
        </div>

        <!-- Jellyfin card -->
        <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-dim)] p-3">
          <div class="flex items-center justify-between">
            <span class="font-[var(--font-display)] text-[13px] font-semibold text-[var(--on-surface)]">Jellyfin</span>
            <span class="rounded-[3px] px-1.5 py-0.5 text-[10.5px] limusc-mono-nums {authStore.hasJellyfin ? 'bg-[var(--secondary-container)] text-[var(--on-secondary-container)]' : 'bg-[var(--surface-high)] text-[var(--on-surface-muted)]'}">
              {authStore.hasJellyfin ? 'Conectado' : 'Desconectado'}
            </span>
          </div>

          {#if authStore.hasJellyfin}
            <div class="mt-2 text-[12px] text-[var(--on-surface-muted)]">
              Servidor: <span class="text-[var(--on-surface)]">{authStore.jellyfinSession?.serverName}</span>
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
                Sincronizar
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
                Desconectar
              </button>
            </div>
          {:else}
            <div class="mt-2.5 flex flex-col gap-2">
              <div class="flex flex-col gap-1">
                <label for="jf-settings-url" class="text-[11px] font-medium text-[var(--on-surface-muted)]">
                  URL del servidor
                </label>
                <input
                  id="jf-settings-url"
                  type="url"
                  bind:value={jfUrl}
                  placeholder="http://servidor:8096"
                  class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)] limusc-mono-nums"
                />
              </div>
              <div class="flex gap-1 text-[11px]" role="group" aria-label="Método de inicio de sesión Jellyfin">
                <button
                  type="button"
                  aria-pressed={jfMethod === 'password'}
                  onclick={() => (jfMethod = 'password')}
                  class="flex-1 rounded-[3px] border px-2 py-0.5 {jfMethod === 'password' ? 'border-[var(--accent)] text-[var(--on-surface)]' : 'border-[var(--outline-variant)] text-[var(--on-surface-muted)]'}"
                >
                  Contraseña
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
                      Usuario
                    </label>
                    <input
                      id="jf-settings-user"
                      type="text"
                      bind:value={jfUser}
                      required
                      placeholder="Usuario"
                      class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface-low)] px-2 py-1 text-[11.5px] text-[var(--on-surface)]"
                    />
                  </div>
                  <div class="flex flex-col gap-1">
                    <label for="jf-settings-pass" class="text-[11px] font-medium text-[var(--on-surface-muted)]">
                      Contraseña
                    </label>
                    <input
                      id="jf-settings-pass"
                      type="password"
                      bind:value={jfPass}
                      placeholder="Contraseña"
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
                    Conectar Jellyfin
                  </button>
                </form>
              {:else if authStore.jellyfinQuickConnect}
                <div class="rounded-[4px] border border-[var(--outline-variant)] bg-[var(--surface)] p-2 text-center">
                  <div class="text-[10px] text-[var(--on-surface-muted)]">Código Quick Connect</div>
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
                    Cancelar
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
                  Generar código QC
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
        Motor de audio y almacenamiento local
      </h2>
      <div class="mt-3 grid gap-2 text-[12px] limusc-mono-nums">
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Backend audio</span>
          <span class="text-[var(--on-surface)]">{playbackStore.snapshot.audioBackend}</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Salida nativa</span>
          <span class="text-[var(--secondary)]">{playbackStore.snapshot.outputDriver} · Gapless RAM</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Caché predictiva en disco</span>
          <span class="text-[var(--secondary)]">Desactivada (estricto)</span>
        </div>
        <div class="flex justify-between border-b border-[var(--outline-variant)]/50 pb-1.5">
          <span class="text-[var(--on-surface-muted)]">Directorio de descargas</span>
          <span class="truncate pl-4 text-[var(--on-surface)]">{downloadsStore.diskUsage.downloadsDir || '~/.local/share/limusc/downloads'}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-[var(--on-surface-muted)]">Uso total</span>
          <span class="text-[var(--on-surface)]">
            {downloadsStore.diskUsage.trackCount} pistas · {formatBytes(downloadsStore.diskUsage.totalBytes)}
          </span>
        </div>
      </div>
    </div>
  </div>
</section>

import * as api from '../api/commands';
import type {
  ConnectionStatusEvent,
  JellyfinPublicInfo,
  JellyfinQuickConnectInit,
  JellyfinSession,
  PlexPinAuth,
  PlexServer,
  PlexSession,
} from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class AuthStore {
  session = $state<PlexSession | null>(null);
  servers = $state<PlexServer[]>([]);
  pinAuth = $state<PlexPinAuth | null>(null);

  jellyfinSession = $state<JellyfinSession | null>(null);
  jellyfinInfo = $state<JellyfinPublicInfo | null>(null);
  jellyfinQuickConnect = $state<JellyfinQuickConnectInit | null>(null);

  loading = $state(false);
  error = $state<string | null>(null);
  connectionStatus = $state<ConnectionStatusEvent>({
    connected: false,
    plexConnected: false,
    jellyfinConnected: false,
    serverName: null,
    jellyfinServerName: null,
    isLocal: false,
    isRelay: false,
    offlineOnly: false,
    message: null,
  });

  private pollTimer: ReturnType<typeof setInterval> | null = null;
  private jfPollTimer: ReturnType<typeof setInterval> | null = null;

  get isAuthenticated(): boolean {
    return this.session?.authenticated ?? false;
  }

  get hasActiveServer(): boolean {
    return Boolean(this.session?.activeServer?.activeUri);
  }

  get hasPlex(): boolean {
    return this.isAuthenticated && this.hasActiveServer;
  }

  get hasJellyfin(): boolean {
    return this.jellyfinSession?.authenticated ?? false;
  }

  get hasAnyServer(): boolean {
    return this.hasPlex || this.hasJellyfin;
  }

  get hasBothProviders(): boolean {
    return this.hasPlex && this.hasJellyfin;
  }

  get offlineOnly(): boolean {
    return this.session?.offlineOnly ?? this.connectionStatus.offlineOnly;
  }

  private recomputeConnectionStatus() {
    const offline = this.session?.offlineOnly ?? false;
    const plexOk = !offline && this.hasPlex;
    const jfOk = !offline && this.hasJellyfin;
    this.connectionStatus = {
      connected: plexOk || jfOk,
      plexConnected: plexOk,
      jellyfinConnected: jfOk,
      serverName: this.session?.activeServer?.name ?? null,
      jellyfinServerName: this.jellyfinSession?.serverName ?? null,
      isLocal: this.session?.activeServer?.isLocal ?? false,
      isRelay: this.session?.activeServer?.isRelay ?? false,
      offlineOnly: offline,
      message: null,
    };
  }

  async loadSession() {
    this.loading = true;
    this.error = null;
    try {
      const [plex, jf] = await Promise.all([api.plexGetSession(), api.jellyfinGetSession()]);
      this.session = plex;
      this.jellyfinSession = jf;
      this.recomputeConnectionStatus();
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  // --- Plex ---

  async startPinLogin(): Promise<PlexPinAuth | null> {
    this.stopPolling();
    this.error = null;
    this.loading = true;
    try {
      const pin = await api.plexStartPinAuth();
      this.pinAuth = pin;
      return pin;
    } catch (e) {
      this.error = extractErrorMessage(e);
      return null;
    } finally {
      this.loading = false;
    }
  }

  startPollingPin(onAuthenticated: () => void) {
    this.stopPolling();
    const pin = this.pinAuth;
    if (!pin) return;

    this.pollTimer = setInterval(async () => {
      try {
        const res = await api.plexPollPinAuth(pin.id);
        if (res.authenticated) {
          this.stopPolling();
          this.pinAuth = null;
          await this.loadSession();
          await this.discoverServers();
          onAuthenticated();
        }
      } catch (e) {
        this.error = extractErrorMessage(e);
      }
    }, 2500);
  }

  stopPolling() {
    if (this.pollTimer) {
      clearInterval(this.pollTimer);
      this.pollTimer = null;
    }
  }

  async discoverServers() {
    this.loading = true;
    this.error = null;
    try {
      this.servers = await api.plexDiscoverServers();
      await this.loadSession();
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async selectServer(serverId: string) {
    this.loading = true;
    this.error = null;
    try {
      await api.plexSelectServer(serverId);
      await this.loadSession();
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

  async logout() {
    this.stopPolling();
    await api.plexLogout();
    this.servers = [];
    this.pinAuth = null;
    await this.loadSession();
  }

  // --- Jellyfin ---

  async probeJellyfin(serverUrl: string): Promise<JellyfinPublicInfo | null> {
    this.error = null;
    this.loading = true;
    try {
      const info = await api.jellyfinProbeServer(serverUrl);
      this.jellyfinInfo = info;
      return info;
    } catch (e) {
      this.jellyfinInfo = null;
      this.error = extractErrorMessage(e);
      return null;
    } finally {
      this.loading = false;
    }
  }

  async loginJellyfinPassword(serverUrl: string, username: string, password: string): Promise<boolean> {
    this.error = null;
    this.loading = true;
    try {
      this.jellyfinSession = await api.jellyfinLoginPassword(serverUrl, username, password);
      this.recomputeConnectionStatus();
      return this.jellyfinSession.authenticated;
    } catch (e) {
      this.error = extractErrorMessage(e);
      return false;
    } finally {
      this.loading = false;
    }
  }

  async startJellyfinQuickConnect(serverUrl: string): Promise<JellyfinQuickConnectInit | null> {
    this.stopJellyfinPolling();
    this.error = null;
    this.loading = true;
    try {
      const init = await api.jellyfinStartQuickConnect(serverUrl);
      this.jellyfinQuickConnect = init;
      return init;
    } catch (e) {
      this.error = extractErrorMessage(e);
      return null;
    } finally {
      this.loading = false;
    }
  }

  startPollingJellyfinQuickConnect(serverUrl: string, onAuthenticated: () => void) {
    this.stopJellyfinPolling();
    const qc = this.jellyfinQuickConnect;
    if (!qc) return;

    this.jfPollTimer = setInterval(async () => {
      try {
        const res = await api.jellyfinPollQuickConnect(serverUrl, qc.secret);
        if (res.authenticated) {
          this.stopJellyfinPolling();
          this.jellyfinQuickConnect = null;
          await this.loadSession();
          onAuthenticated();
        }
      } catch (e) {
        this.error = extractErrorMessage(e);
      }
    }, 2500);
  }

  stopJellyfinPolling() {
    if (this.jfPollTimer) {
      clearInterval(this.jfPollTimer);
      this.jfPollTimer = null;
    }
  }

  async logoutJellyfin() {
    this.stopJellyfinPolling();
    this.jellyfinQuickConnect = null;
    this.jellyfinInfo = null;
    await api.jellyfinLogout();
    await this.loadSession();
  }

  // --- Shared ---

  async toggleOfflineOnly(next?: boolean) {
    const target = next ?? !this.offlineOnly;
    try {
      const status = await api.setOfflineMode(target);
      this.connectionStatus = status;
      if (this.session) {
        this.session = { ...this.session, offlineOnly: target };
      }
    } catch (e) {
      this.error = extractErrorMessage(e);
    }
  }

  applyConnectionStatus(ev: ConnectionStatusEvent) {
    this.connectionStatus = ev;
    if (this.session) {
      this.session = { ...this.session, offlineOnly: ev.offlineOnly };
    }
  }
}

export const authStore = new AuthStore();

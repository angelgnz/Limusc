import * as api from '../api/commands';
import type { ConnectionStatusEvent, PlexPinAuth, PlexServer, PlexSession } from '../types';
import { extractErrorMessage } from '../utils/colorExtract';

class AuthStore {
  session = $state<PlexSession | null>(null);
  servers = $state<PlexServer[]>([]);
  pinAuth = $state<PlexPinAuth | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  connectionStatus = $state<ConnectionStatusEvent>({
    connected: false,
    serverName: null,
    isLocal: false,
    isRelay: false,
    offlineOnly: false,
    message: null,
  });

  private pollTimer: ReturnType<typeof setInterval> | null = null;

  get isAuthenticated(): boolean {
    return this.session?.authenticated ?? false;
  }

  get hasActiveServer(): boolean {
    return Boolean(this.session?.activeServer?.activeUri);
  }

  get offlineOnly(): boolean {
    return this.session?.offlineOnly ?? this.connectionStatus.offlineOnly;
  }

  async loadSession() {
    this.loading = true;
    this.error = null;
    try {
      const s = await api.plexGetSession();
      this.session = s;
      this.connectionStatus = {
        connected: s.authenticated && Boolean(s.activeServer?.activeUri) && !s.offlineOnly,
        serverName: s.activeServer?.name ?? null,
        isLocal: s.activeServer?.isLocal ?? false,
        isRelay: s.activeServer?.isRelay ?? false,
        offlineOnly: s.offlineOnly,
        message: null,
      };
    } catch (e) {
      this.error = extractErrorMessage(e);
    } finally {
      this.loading = false;
    }
  }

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

  async logout() {
    this.stopPolling();
    await api.plexLogout();
    this.servers = [];
    this.pinAuth = null;
    await this.loadSession();
  }

  applyConnectionStatus(ev: ConnectionStatusEvent) {
    this.connectionStatus = ev;
    if (this.session) {
      this.session = { ...this.session, offlineOnly: ev.offlineOnly };
    }
  }
}

export const authStore = new AuthStore();

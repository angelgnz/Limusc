import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  ConnectionStatusEvent,
  DownloadProgressEvent,
  PlaybackProgressEvent,
  PlaybackStateSnapshot,
  TrackChangedEvent,
} from '../types';

export interface LimuscEventHandlers {
  onPlaybackState?: (snap: PlaybackStateSnapshot) => void;
  onPlaybackProgress?: (ev: PlaybackProgressEvent) => void;
  onTrackChanged?: (ev: TrackChangedEvent) => void;
  onPlaybackError?: (message: string) => void;
  onDownloadProgress?: (ev: DownloadProgressEvent) => void;
  onConnectionStatus?: (ev: ConnectionStatusEvent) => void;
  onCoverPlaceholders?: (batch: Record<string, string>) => void;
}

export async function subscribeLimuscEvents(handlers: LimuscEventHandlers): Promise<() => void> {
  const unlisteners: UnlistenFn[] = [];

  if (handlers.onPlaybackState) {
    unlisteners.push(
      await listen<PlaybackStateSnapshot>('playback:state', (e) => handlers.onPlaybackState?.(e.payload)),
    );
  }
  if (handlers.onPlaybackProgress) {
    unlisteners.push(
      await listen<PlaybackProgressEvent>('playback:progress', (e) => handlers.onPlaybackProgress?.(e.payload)),
    );
  }
  if (handlers.onTrackChanged) {
    unlisteners.push(
      await listen<TrackChangedEvent>('playback:track-changed', (e) => handlers.onTrackChanged?.(e.payload)),
    );
  }
  if (handlers.onPlaybackError) {
    unlisteners.push(
      await listen<{ message: string }>('playback:error', (e) => handlers.onPlaybackError?.(e.payload.message)),
    );
  }
  if (handlers.onDownloadProgress) {
    unlisteners.push(
      await listen<DownloadProgressEvent>('download:progress', (e) => handlers.onDownloadProgress?.(e.payload)),
    );
  }
  if (handlers.onConnectionStatus) {
    unlisteners.push(
      await listen<ConnectionStatusEvent>('plex:connection-status', (e) => handlers.onConnectionStatus?.(e.payload)),
    );
  }
  if (handlers.onCoverPlaceholders) {
    unlisteners.push(
      await listen<Record<string, string>>('covers:placeholders', (e) => handlers.onCoverPlaceholders?.(e.payload)),
    );
  }

  return () => {
    for (const unlisten of unlisteners) {
      unlisten();
    }
  };
}

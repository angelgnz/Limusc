pub mod audio_engine;
pub mod commands;
pub mod db;
pub mod download_manager;
pub mod error;
pub mod jellyfin_api;
pub mod models;
pub mod mpris;
pub mod plex_api;
pub mod providers;
pub mod theme;
pub mod tray;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

use crate::audio_engine::AudioEngine;
use crate::db::Database;
use crate::download_manager::DownloadManager;
use crate::jellyfin_api::JellyfinClient;
use crate::plex_api::PlexClient;
use crate::providers::MediaHub;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub hub: MediaHub,
    pub audio: AudioEngine,
    pub downloads: DownloadManager,
    pub close_to_tray: Arc<AtomicBool>,
}

/// Shows, unminimizes and focuses the main window (used by tray and MPRIS `Raise`).
pub fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,limusc=debug")),
        )
        .try_init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db = Database::open_default().expect("failed to initialize local SQLite database");
            let plex = PlexClient::new(db.clone()).expect("failed to initialize PlexClient");
            let jellyfin =
                JellyfinClient::new(db.clone()).expect("failed to initialize JellyfinClient");
            let hub = MediaHub::new(plex, jellyfin, db.clone());

            let (mpris_tx, mpris_rx) = tokio::sync::broadcast::channel(64);
            let audio = AudioEngine::spawn(app.handle().clone(), db.clone(), hub.clone(), mpris_tx);
            let downloads = DownloadManager::spawn(app.handle().clone(), db.clone(), hub.clone());

            mpris::spawn_mpris_server(app.handle().clone(), audio.clone(), mpris_rx);

            let close_to_tray = Arc::new(AtomicBool::new(
                db.get_setting("close_to_tray")
                    .ok()
                    .flatten()
                    .map(|v| v != "false")
                    .unwrap_or(true),
            ));

            if let Err(err) = tray::setup_tray(app.handle(), audio.clone()) {
                tracing::warn!("System tray unavailable: {err}");
            }

            app.manage(AppState {
                db,
                hub,
                audio,
                downloads,
                close_to_tray,
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let keep = window
                    .try_state::<AppState>()
                    .map(|s| s.close_to_tray.load(Ordering::Relaxed))
                    .unwrap_or(false);
                if keep {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // Auth & servers (Plex + Jellyfin)
            commands::auth::plex_start_pin_auth,
            commands::auth::plex_poll_pin_auth,
            commands::auth::plex_get_session,
            commands::auth::plex_discover_servers,
            commands::auth::plex_select_server,
            commands::auth::plex_logout,
            commands::auth::jellyfin_probe_server,
            commands::auth::jellyfin_login_password,
            commands::auth::jellyfin_start_quick_connect,
            commands::auth::jellyfin_poll_quick_connect,
            commands::auth::jellyfin_get_session,
            commands::auth::jellyfin_logout,
            // Library
            commands::library::get_albums,
            commands::library::get_album_tracks,
            commands::library::get_artists,
            commands::library::get_playlists,
            commands::library::get_playlist_tracks,
            commands::library::search_library,
            commands::library::get_cover_path,
            // Playback (100% Rust via libmpv)
            commands::playback::play_track,
            commands::playback::play_album,
            commands::playback::play_playlist,
            commands::playback::enqueue_track,
            commands::playback::enqueue_tracks,
            commands::playback::enqueue_album,
            commands::playback::enqueue_playlist,
            commands::playback::remove_queue_item,
            commands::playback::reorder_queue_item,
            commands::playback::clear_upcoming_queue,
            commands::playback::toggle_pause,
            commands::playback::play,
            commands::playback::pause,
            commands::playback::stop_playback,
            commands::playback::next_track,
            commands::playback::prev_track,
            commands::playback::seek,
            commands::playback::set_volume,
            commands::playback::jump_to_queue_index,
            commands::playback::get_playback_state,
            // Downloads & Offline
            commands::downloads::download_track,
            commands::downloads::download_album,
            commands::downloads::download_playlist,
            commands::downloads::remove_download,
            commands::downloads::remove_playlist_downloads,
            commands::downloads::list_downloads,
            commands::downloads::list_downloaded_albums,
            commands::downloads::get_disk_usage,
            commands::downloads::set_offline_mode,
            commands::downloads::get_offline_mode,
            // System theme & window mode
            commands::system::load_system_palette,
            commands::system::set_mini_player_mode,
            commands::system::get_close_to_tray,
            commands::system::set_close_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Limusc Tauri application");
}

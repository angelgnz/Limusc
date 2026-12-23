use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::models::{PlexPinAuth, PlexPinPollResult, PlexServer, PlexSession};
use crate::AppState;

#[tauri::command]
pub async fn plex_start_pin_auth(state: State<'_, AppState>) -> AppResult<PlexPinAuth> {
    state.plex.start_pin_auth().await
}

#[tauri::command]
pub async fn plex_poll_pin_auth(
    state: State<'_, AppState>,
    pin_id: u64,
) -> AppResult<PlexPinPollResult> {
    state.plex.poll_pin_auth(pin_id).await
}

#[tauri::command]
pub async fn plex_get_session(state: State<'_, AppState>) -> AppResult<PlexSession> {
    Ok(state.plex.session().await)
}

#[tauri::command]
pub async fn plex_discover_servers(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Vec<PlexServer>> {
    let servers = state.plex.discover_servers().await?;
    let status = state.plex.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(servers)
}

#[tauri::command]
pub async fn plex_select_server(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: String,
) -> AppResult<PlexServer> {
    let server = state.plex.select_server(&server_id).await?;
    let status = state.plex.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(server)
}

#[tauri::command]
pub async fn plex_logout(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    state.plex.logout().await?;
    let status = state.plex.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(())
}

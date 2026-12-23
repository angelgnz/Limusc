use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::models::{
    JellyfinPublicInfo, JellyfinQuickConnectInit, JellyfinQuickConnectPoll, JellyfinSession,
    PlexPinAuth, PlexPinPollResult, PlexServer, PlexSession,
};
use crate::AppState;

// --- Plex ---

#[tauri::command]
pub async fn plex_start_pin_auth(state: State<'_, AppState>) -> AppResult<PlexPinAuth> {
    state.hub.plex.start_pin_auth().await
}

#[tauri::command]
pub async fn plex_poll_pin_auth(
    state: State<'_, AppState>,
    pin_id: u64,
) -> AppResult<PlexPinPollResult> {
    state.hub.plex.poll_pin_auth(pin_id).await
}

#[tauri::command]
pub async fn plex_get_session(state: State<'_, AppState>) -> AppResult<PlexSession> {
    Ok(state.hub.plex.session().await)
}

#[tauri::command]
pub async fn plex_discover_servers(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Vec<PlexServer>> {
    let servers = state.hub.plex.discover_servers().await?;
    let status = state.hub.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(servers)
}

#[tauri::command]
pub async fn plex_select_server(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: String,
) -> AppResult<PlexServer> {
    let server = state.hub.plex.select_server(&server_id).await?;
    let status = state.hub.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(server)
}

#[tauri::command]
pub async fn plex_logout(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    state.hub.plex.logout().await?;
    let status = state.hub.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(())
}

// --- Jellyfin ---

#[tauri::command]
pub async fn jellyfin_probe_server(
    state: State<'_, AppState>,
    server_url: String,
) -> AppResult<JellyfinPublicInfo> {
    state.hub.jellyfin.probe_server(&server_url).await
}

#[tauri::command]
pub async fn jellyfin_login_password(
    app: AppHandle,
    state: State<'_, AppState>,
    server_url: String,
    username: String,
    password: String,
) -> AppResult<JellyfinSession> {
    let session = state
        .hub
        .jellyfin
        .login_with_password(&server_url, &username, &password)
        .await?;
    let status = state.hub.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(session)
}

#[tauri::command]
pub async fn jellyfin_start_quick_connect(
    state: State<'_, AppState>,
    server_url: String,
) -> AppResult<JellyfinQuickConnectInit> {
    state.hub.jellyfin.start_quick_connect(&server_url).await
}

#[tauri::command]
pub async fn jellyfin_poll_quick_connect(
    app: AppHandle,
    state: State<'_, AppState>,
    server_url: String,
    secret: String,
) -> AppResult<JellyfinQuickConnectPoll> {
    let res = state
        .hub
        .jellyfin
        .poll_quick_connect(&server_url, &secret)
        .await?;
    if res.authenticated {
        let status = state.hub.connection_status().await;
        let _ = app.emit("plex:connection-status", status);
    }
    Ok(res)
}

#[tauri::command]
pub async fn jellyfin_get_session(state: State<'_, AppState>) -> AppResult<JellyfinSession> {
    Ok(state.hub.jellyfin.session().await)
}

#[tauri::command]
pub async fn jellyfin_logout(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    state.hub.jellyfin.logout().await?;
    let status = state.hub.connection_status().await;
    let _ = app.emit("plex:connection-status", status);
    Ok(())
}

use std::sync::atomic::Ordering;

use tauri::{LogicalSize, Size, State, WebviewWindow};

use crate::error::{AppError, AppResult};
use crate::models::SystemPalette;
use crate::theme;
use crate::AppState;

#[tauri::command]
pub async fn load_system_palette(
    state: State<'_, AppState>,
    path: Option<String>,
) -> AppResult<SystemPalette> {
    if let Some(ref p) = path {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            let _ = state.db.set_setting("system_palette_path", trimmed);
        }
    }
    let resolved_path = match path {
        Some(p) if !p.trim().is_empty() => Some(p),
        _ => state.db.get_setting("system_palette_path").ok().flatten(),
    };
    Ok(theme::load_palette(resolved_path.as_deref()))
}

#[tauri::command]
pub async fn get_close_to_tray(state: State<'_, AppState>) -> AppResult<bool> {
    Ok(state.close_to_tray.load(Ordering::Relaxed))
}

#[tauri::command]
pub async fn set_close_to_tray(state: State<'_, AppState>, enabled: bool) -> AppResult<bool> {
    state.close_to_tray.store(enabled, Ordering::Relaxed);
    state
        .db
        .set_setting("close_to_tray", if enabled { "true" } else { "false" })?;
    Ok(enabled)
}

#[tauri::command]
pub async fn set_mini_player_mode(
    window: WebviewWindow,
    enabled: bool,
    always_on_top: Option<bool>,
) -> AppResult<()> {
    if enabled {
        window
            .set_min_size(Some(Size::Logical(LogicalSize::new(320.0, 160.0))))
            .map_err(|e| AppError::Config(e.to_string()))?;
        window
            .set_size(Size::Logical(LogicalSize::new(380.0, 210.0)))
            .map_err(|e| AppError::Config(e.to_string()))?;
        if let Some(aot) = always_on_top {
            let _ = window.set_always_on_top(aot);
        }
    } else {
        window
            .set_always_on_top(false)
            .map_err(|e| AppError::Config(e.to_string()))?;
        window
            .set_min_size(Some(Size::Logical(LogicalSize::new(340.0, 168.0))))
            .map_err(|e| AppError::Config(e.to_string()))?;
        window
            .set_size(Size::Logical(LogicalSize::new(1240.0, 800.0)))
            .map_err(|e| AppError::Config(e.to_string()))?;
    }
    Ok(())
}

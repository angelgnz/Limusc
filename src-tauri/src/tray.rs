use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::audio_engine::{AudioCommand, AudioEngine};

fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
            let _ = win.hide();
            return;
        }
    }
    crate::show_main_window(app);
}

pub fn setup_tray(app: &AppHandle, audio: AudioEngine) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Mostrar / Ocultar Limusc", true, None::<&str>)?;
    let play_pause =
        MenuItem::with_id(app, "play_pause", "Reproducir / Pausar", true, None::<&str>)?;
    let next = MenuItem::with_id(app, "next", "Pista siguiente", true, None::<&str>)?;
    let prev = MenuItem::with_id(app, "prev", "Pista anterior", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[&show, &sep1, &play_pause, &next, &prev, &sep2, &quit],
    )?;

    let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))
        .ok()
        .or_else(|| app.default_window_icon().cloned());

    let audio_menu = audio.clone();
    let mut builder = TrayIconBuilder::with_id("limusc-tray")
        .tooltip("Limusc")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "show" => toggle_main_window(app),
            "play_pause" => {
                let _ = audio_menu.send(AudioCommand::TogglePause);
            }
            "next" => {
                let _ = audio_menu.send(AudioCommand::Next);
            }
            "prev" => {
                let _ = audio_menu.send(AudioCommand::Prev);
            }
            "quit" => {
                let _ = audio_menu.send(AudioCommand::Stop);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

//! Writiq for Windows (and other desktops).
//!
//! The writing app and the quick-fix panel are the shared web UI in `apps/studio`. This shell
//! adds what a browser can't do: a fix-anywhere shortcut that works in every app, a tray icon,
//! starting with Windows, native file dialogs, and the optional local AI model.

mod ai;
mod files;
mod quick;
#[cfg(windows)]
mod win;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+W";

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Change the fix-anywhere shortcut. Fails (and keeps the old one) if the new one is invalid or
/// already taken by another app.
#[tauri::command]
fn set_hotkey(app: AppHandle, shortcut: String) -> Result<(), String> {
    let new: Shortcut = shortcut.parse().map_err(|e| format!("“{shortcut}” isn't a shortcut Writiq understands: {e}"))?;
    let gs = app.global_shortcut();
    let state = app.state::<quick::QuickState>();
    let old = state.hotkey.lock().unwrap().clone();
    if let Some(old) = &old {
        let _ = gs.unregister(*old);
    }
    match gs.register(new) {
        Ok(()) => {
            *state.hotkey.lock().unwrap() = Some(new);
            Ok(())
        }
        Err(e) => {
            if let Some(old) = old {
                let _ = gs.register(old);
            }
            Err(format!("Another app is already using {shortcut}. Choose a different shortcut. ({e})"))
        }
    }
}

#[tauri::command]
fn set_launch_at_login(app: AppHandle, enabled: bool) -> Result<(), String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())
}

/// Whether Writiq is registered to start with Windows (the real state, not a saved preference).
#[tauri::command]
fn launch_at_login(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Fix-anywhere only works while Writiq is running, so on first run Writiq registers itself to
/// start (quietly, in the tray) with Windows. This happens once; turning it off in Settings sticks.
fn apply_default_autostart(app: &tauri::App) {
    let Ok(dir) = app.path().app_config_dir() else { return };
    let marker = dir.join("autostart-default-applied");
    if marker.exists() {
        return;
    }
    if app.autolaunch().enable().is_ok() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&marker, b"1");
    }
}

/// Open a web page (licence, model source) in the writer's browser. Only https links.
#[tauri::command]
fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !url.starts_with("https://") {
        return Err("Only secure web links can be opened.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "platform": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "localAi": cfg!(feature = "llama"),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        quick::trigger(app.clone());
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--background"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(quick::QuickState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(ai::AiState::new(&handle)?);

            // Fix-anywhere shortcut. If it's taken, Writiq still runs; Settings lets the writer pick another.
            if let Ok(sc) = DEFAULT_HOTKEY.parse::<Shortcut>() {
                if app.global_shortcut().register(sc).is_ok() {
                    *app.state::<quick::QuickState>().hotkey.lock().unwrap() = Some(sc);
                }
            }

            apply_default_autostart(app);

            // Tray icon: Writiq stays available while its window is closed.
            let open = MenuItem::with_id(app, "open", "Open Writiq", true, None::<&str>)?;
            let fix = MenuItem::with_id(app, "quick", "Quick fix", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Writiq", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &fix, &PredefinedMenuItem::separator(app)?, &quit])?;
            TrayIconBuilder::with_id("writiq")
                .icon(app.default_window_icon().cloned().expect("bundle icon"))
                .tooltip("Writiq: select text in any app and press Ctrl+Alt+W")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show_main(app),
                    "quick" => quick::open_empty(app.clone()),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            // Started with Windows: stay in the tray until needed.
            if std::env::args().any(|a| a == "--background") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            // Closing the main window keeps Writiq in the tray so the shortcut keeps working.
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let _ = window.hide();
            }
            ("quick", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                quick::dismiss(window.app_handle(), false);
            }
            ("quick", WindowEvent::Focused(false)) => quick::on_blur(window.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            set_hotkey,
            set_launch_at_login,
            launch_at_login,
            app_info,
            open_external,
            files::open_text_file,
            files::save_text_file,
            quick::quick_pending,
            quick::quick_commit,
            quick::quick_close,
            ai::ai_status,
            ai::ai_download,
            ai::ai_cancel_download,
            ai::ai_remove,
            ai::ai_activate,
            ai::ai_generate,
            ai::ai_stop,
        ])
        .run(tauri::generate_context!())
        .expect("Writiq failed to start");
}

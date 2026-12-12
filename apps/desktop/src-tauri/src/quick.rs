//! Fix anywhere: the shortcut opens the quick panel with the text selected in whatever app the
//! writer is using, and puts the corrected text back.
//!
//! Text is read with a simulated Copy and written back with a simulated Paste. The clipboard's
//! previous text is restored afterwards. Nothing leaves the computer.

use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};
use tauri_plugin_global_shortcut::Shortcut;

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Incoming {
    text: String,
    app: Option<String>,
    captured: bool,
    /// Whether the text can be pasted back into the app it came from.
    paste_back: bool,
}

#[derive(Default)]
pub struct QuickState {
    pub hotkey: Mutex<Option<Shortcut>>,
    pending: Mutex<Option<Incoming>>,
    /// The window the text came from, to paste back into.
    target: Mutex<Option<isize>>,
    busy: AtomicBool,
    committing: AtomicBool,
}

/// Shortcut pressed: capture the selection from the app in front, then show the panel.
pub fn trigger(app: AppHandle) {
    // First thing, while Alt is certainly still held: stop the app in front from treating the
    // Alt release as "open the menu bar" (see win::mask_menu_activation).
    #[cfg(windows)]
    crate::win::mask_menu_activation();
    let state = app.state::<QuickState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    // If the panel itself is in front, the shortcut just closes it.
    if app.get_webview_window("quick").is_some_and(|w| w.is_focused().unwrap_or(false)) {
        state.busy.store(false, Ordering::SeqCst);
        dismiss(&app, true);
        return;
    }
    std::thread::spawn(move || {
        #[cfg(windows)]
        let (incoming, target) = {
            let c = crate::win::capture_selection();
            (
                Incoming { captured: c.text.is_some(), text: c.text.unwrap_or_default(), app: c.app_name, paste_back: true },
                Some(c.hwnd),
            )
        };
        #[cfg(not(windows))]
        let (incoming, target) = (Incoming::default(), None);

        let st = app.state::<QuickState>();
        *st.pending.lock().unwrap() = Some(incoming);
        *st.target.lock().unwrap() = target;
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            show(&handle);
            handle.state::<QuickState>().busy.store(false, Ordering::SeqCst);
        });
    });
}

/// Open the panel without capturing anything (from the tray menu).
pub fn open_empty(app: AppHandle) {
    let st = app.state::<QuickState>();
    *st.pending.lock().unwrap() = Some(Incoming::default());
    *st.target.lock().unwrap() = None;
    show(&app);
}

fn show(app: &AppHandle) {
    let Some(w) = app.get_webview_window("quick") else { return };
    place_near_cursor(app, &w);
    let _ = w.show();
    let _ = w.set_focus();
    if let Some(p) = app.state::<QuickState>().pending.lock().unwrap().clone() {
        let _ = app.emit_to("quick", "quick://text", p);
    }
}

/// Put the panel beside the pointer, kept inside the screen the pointer is on.
fn place_near_cursor(app: &AppHandle, w: &tauri::WebviewWindow) {
    let Ok(cursor) = app.cursor_position() else { return };
    let Ok(Some(mon)) = app.monitor_from_point(cursor.x, cursor.y) else { return };
    let (mx, my) = (mon.position().x as f64, mon.position().y as f64);
    let (mw, mh) = (mon.size().width as f64, mon.size().height as f64);
    // A window that has never been shown may report no size yet; use its configured size.
    let (ww, wh) = match w.outer_size() {
        Ok(s) if s.width > 100 && s.height > 100 => (s.width as f64, s.height as f64),
        _ => (520.0 * mon.scale_factor(), 560.0 * mon.scale_factor()),
    };
    let gap = 16.0 * mon.scale_factor();
    let mut x = cursor.x + gap;
    let mut y = cursor.y + gap;
    if x + ww > mx + mw {
        x = (cursor.x - gap - ww).max(mx);
    }
    if y + wh > my + mh - 48.0 {
        y = (cursor.y - gap - wh).max(my);
    }
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// Hide the panel; optionally hand focus back to the app the text came from.
pub fn dismiss(app: &AppHandle, restore_focus: bool) {
    if let Some(w) = app.get_webview_window("quick") {
        let _ = w.hide();
    }
    let target = app.state::<QuickState>().target.lock().unwrap().take();
    #[cfg(windows)]
    if restore_focus {
        if let Some(hwnd) = target {
            crate::win::focus(hwnd);
        }
    }
    #[cfg(not(windows))]
    let _ = (target, restore_focus);
}

pub fn on_blur(app: &AppHandle) {
    let st = app.state::<QuickState>();
    if st.committing.load(Ordering::SeqCst) || st.busy.load(Ordering::SeqCst) {
        return;
    }
    if app.get_webview_window("quick").is_some_and(|w| w.is_visible().unwrap_or(false)) {
        dismiss(app, false);
    }
}

#[tauri::command]
pub fn quick_pending(app: AppHandle) -> Option<Incoming> {
    app.state::<QuickState>().pending.lock().unwrap().clone()
}

/// Put the finished text back where it came from (or on the clipboard if there's nowhere to put it).
#[tauri::command]
pub async fn quick_commit(app: AppHandle, text: String) -> Result<&'static str, String> {
    let st = app.state::<QuickState>();
    st.committing.store(true, Ordering::SeqCst);
    let target = st.target.lock().unwrap().take();
    if let Some(w) = app.get_webview_window("quick") {
        let _ = w.hide();
    }
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<&'static str, String> {
        #[cfg(windows)]
        if let Some(hwnd) = target {
            return crate::win::paste_into(hwnd, &text).map(|_| "pasted");
        }
        let _ = target;
        arboard::Clipboard::new()
            .and_then(|mut c| c.set_text(text))
            .map(|_| "copied")
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?;
    st.committing.store(false, Ordering::SeqCst);
    result
}

#[tauri::command]
pub fn quick_close(app: AppHandle) {
    dismiss(&app, true);
}

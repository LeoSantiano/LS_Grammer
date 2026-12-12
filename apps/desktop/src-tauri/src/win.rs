//! Windows specifics for fix-anywhere: which window is in front, simulated Copy and Paste, and
//! careful clipboard handling.
//!
//! Limits, by design of Windows: apps running as administrator don't accept simulated keys from
//! a normal app (User Interface Privilege Isolation), and a few apps copy the whole line when
//! nothing is selected.

use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
    VK_C, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow};
use windows::core::PWSTR;

pub struct Capture {
    pub text: Option<String>,
    pub app_name: Option<String>,
    pub hwnd: isize,
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut core::ffi::c_void)
}

/// Wait until the writer lets go of Ctrl, Alt, Shift and Windows, so a simulated Ctrl+C isn't
/// read as Ctrl+Alt+C.
fn wait_for_modifiers_released(timeout: Duration) {
    let start = Instant::now();
    let held = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } as u16 & 0x8000 != 0;
    while start.elapsed() < timeout {
        if ![VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].iter().any(|vk| held(*vk)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(12));
    }
}

/// An unassigned virtual-key code (the same one AutoHotkey uses as its "menu mask" key).
const VK_MASK: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

/// If Alt or Windows is still held from the shortcut, tap an unassigned key now.
///
/// The hotkey consumes the letter, so the app in front only ever sees Alt go down and up on its
/// own, and a lone Alt tap opens its menu bar (or key tips in Office and Notepad). In menu mode
/// the app swallows the simulated Ctrl+C and Ctrl+V, which is why "fix anywhere" captured nothing
/// and pasted nothing. Any key in between makes the Alt release an ordinary chord release. The
/// same applies to a lone Windows key and the Start menu.
pub fn mask_menu_activation() {
    let held = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } as u16 & 0x8000 != 0;
    if [VK_MENU, VK_LWIN, VK_RWIN].iter().any(|vk| held(*vk)) {
        let inputs = [key(VK_MASK, false), key(VK_MASK, true)];
        // SAFETY: a valid slice of keyboard INPUT structures with the matching element size.
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn ctrl_chord(letter: VIRTUAL_KEY) {
    let inputs = [key(VK_CONTROL, false), key(letter, false), key(letter, true), key(VK_CONTROL, true)];
    // SAFETY: a valid slice of keyboard INPUT structures with the matching element size.
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn clipboard_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

fn set_clipboard_text(text: &str) -> Result<(), String> {
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_owned())).map_err(|e| e.to_string())
}

/// Restore the clipboard's earlier text, if it had text. (Pictures and files on the clipboard
/// can't be put back by Writiq; the corrected text stays there instead.)
fn restore_clipboard(previous: Option<String>) {
    if let Some(t) = previous {
        let _ = set_clipboard_text(&t);
    }
}

pub fn app_name(h: isize) -> Option<String> {
    let mut pid = 0u32;
    // SAFETY: plain Win32 calls with valid out-pointers; the process handle is closed below.
    unsafe {
        GetWindowThreadProcessId(hwnd(h), Some(&mut pid));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(process);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let stem = std::path::Path::new(&path).file_stem()?.to_string_lossy().to_lowercase();
        Some(friendly_name(&stem))
    }
}

/// A recognisable name for common apps; otherwise the program's own name.
fn friendly_name(stem: &str) -> String {
    let known = match stem {
        "winword" => "Word",
        "outlook" | "olk" => "Outlook",
        "powerpnt" => "PowerPoint",
        "excel" => "Excel",
        "onenote" => "OneNote",
        "chrome" => "Chrome",
        "msedge" => "Edge",
        "firefox" => "Firefox",
        "brave" => "Brave",
        "opera" => "Opera",
        "notepad" => "Notepad",
        "ms-teams" | "teams" => "Teams",
        "slack" => "Slack",
        "whatsapp" | "whatsapp.root" => "WhatsApp",
        "telegram" => "Telegram",
        "discord" => "Discord",
        "code" => "VS Code",
        "thunderbird" => "Thunderbird",
        "obsidian" => "Obsidian",
        "notion" => "Notion",
        "wordpad" => "WordPad",
        "soffice" | "swriter" => "LibreOffice",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_string();
    }
    let mut c = stem.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Copy the selection from the window in front without disturbing the clipboard.
pub fn capture_selection() -> Capture {
    // SAFETY: GetForegroundWindow has no preconditions.
    let front = unsafe { GetForegroundWindow() }.0 as isize;
    let name = app_name(front);
    wait_for_modifiers_released(Duration::from_millis(1200));
    let previous = clipboard_text();
    // SAFETY: no preconditions.
    let before = unsafe { GetClipboardSequenceNumber() };
    ctrl_chord(VK_C);
    let start = Instant::now();
    let mut copied = false;
    while start.elapsed() < Duration::from_millis(450) {
        std::thread::sleep(Duration::from_millis(15));
        // SAFETY: no preconditions.
        if unsafe { GetClipboardSequenceNumber() } != before {
            copied = true;
            // Give the app a moment to finish writing every clipboard format.
            std::thread::sleep(Duration::from_millis(30));
            break;
        }
    }
    let text = if copied { clipboard_text().filter(|t| !t.is_empty()) } else { None };
    if copied {
        restore_clipboard(previous);
    }
    Capture { text, app_name: name, hwnd: front }
}

pub fn focus(h: isize) {
    // SAFETY: IsWindow guards against windows that closed meanwhile.
    unsafe {
        if IsWindow(Some(hwnd(h))).as_bool() {
            let _ = SetForegroundWindow(hwnd(h));
        }
    }
}

/// Bring the original window back and paste the text into it, then restore the clipboard.
pub fn paste_into(h: isize, text: &str) -> Result<(), String> {
    // SAFETY: as in `focus`.
    if !unsafe { IsWindow(Some(hwnd(h))) }.as_bool() {
        set_clipboard_text(text)?;
        return Err("The app you were writing in has closed, so the text is on the clipboard.".into());
    }
    focus(h);
    std::thread::sleep(Duration::from_millis(90));
    let previous = clipboard_text();
    set_clipboard_text(text)?;
    std::thread::sleep(Duration::from_millis(20));
    ctrl_chord(VK_V);
    // Let the app read the clipboard before the old contents return.
    std::thread::sleep(Duration::from_millis(400));
    restore_clipboard(previous);
    Ok(())
}

//! Opening and saving plain-text drafts with native dialogs.

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct OpenedFile {
    name: String,
    text: String,
}

/// Largest file Writiq opens as a draft (plain text, so this is a very long document).
const MAX_BYTES: u64 = 8 * 1024 * 1024;

#[tauri::command]
pub async fn open_text_file(app: AppHandle) -> Result<Option<OpenedFile>, String> {
    let Some(picked) = app
        .dialog()
        .file()
        .add_filter("Text", &["txt", "md", "markdown", "text"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    let len = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if len > MAX_BYTES {
        return Err("That file is too large to open as a draft (over 8 MB).".into());
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "That file isn't plain UTF-8 text.".to_string())?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Some(OpenedFile { name, text }))
}

#[tauri::command]
pub async fn save_text_file(app: AppHandle, suggested_name: String, text: String) -> Result<bool, String> {
    let Some(picked) = app
        .dialog()
        .file()
        .set_file_name(&suggested_name)
        .add_filter("Text", &["txt"])
        .add_filter("Markdown", &["md"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

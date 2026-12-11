//! Commands for the optional local AI model: catalogue, verified downloads, and generation.

use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, State};
use writiq_ai::{catalog, download, store::Store, ModelEntry};

#[cfg(feature = "llama")]
use writiq_ai::runtime::{GenParams, Runtime};
#[cfg(not(feature = "llama"))]
type GenParams = serde_json::Value;

pub struct AiState {
    store: Store,
    #[cfg(feature = "llama")]
    runtime: Mutex<Option<Runtime>>,
    active: Mutex<Option<String>>,
    stop: Arc<AtomicBool>,
    downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl AiState {
    pub fn new(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = app.path().app_local_data_dir()?.join("models");
        Ok(Self {
            store: Store::new(dir)?,
            #[cfg(feature = "llama")]
            runtime: Mutex::new(None),
            active: Mutex::new(None),
            stop: Arc::new(AtomicBool::new(false)),
            downloads: Mutex::new(HashMap::new()),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    #[serde(flatten)]
    entry: ModelEntry,
    installed: bool,
    downloading: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStatus {
    supported: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    models: Vec<ModelStatus>,
    active: Option<String>,
    ram_gb: Option<f64>,
    threads: Option<i32>,
    models_folder: String,
}

fn support() -> Result<(), String> {
    #[cfg(feature = "llama")]
    {
        writiq_ai::runtime::cpu_supported()
    }
    #[cfg(not(feature = "llama"))]
    {
        Err("This build of Writiq was made without local AI. Checking works fully.".into())
    }
}

#[tauri::command]
pub fn ai_status(state: State<'_, AiState>) -> AiStatus {
    let downloading = state.downloads.lock().unwrap();
    let models = catalog::models()
        .into_iter()
        .map(|entry| ModelStatus {
            installed: state.store.installed(&entry.id).is_some(),
            downloading: downloading.contains_key(&entry.id),
            entry,
        })
        .collect();
    let supported = support();
    AiStatus {
        supported: supported.is_ok(),
        reason: supported.err(),
        models,
        active: state.active.lock().unwrap().clone(),
        ram_gb: writiq_ai::total_ram_gb(),
        #[cfg(feature = "llama")]
        threads: Some(writiq_ai::runtime::default_threads()),
        #[cfg(not(feature = "llama"))]
        threads: None,
        models_folder: state.store.dir().display().to_string(),
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadEvent<'a> {
    id: &'a str,
    received: u64,
    total: u64,
    stage: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

#[tauri::command]
pub async fn ai_download(app: AppHandle, id: String) -> Result<(), String> {
    let entry = catalog::find(&id).ok_or("Unknown model.")?;
    let state = app.state::<AiState>();
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut d = state.downloads.lock().unwrap();
        if d.contains_key(&id) {
            return Err("This model is already downloading.".into());
        }
        d.insert(id.clone(), cancel.clone());
    }
    let emit = |received: u64, total: u64, stage: &str, message: Option<String>| {
        let _ = app.emit("ai://download", DownloadEvent { id: &id, received, total, stage, message });
    };
    let result = download::download(&entry, &state.store, &cancel, |p| {
        let stage = match p.stage {
            download::Stage::Downloading => "downloading",
            download::Stage::Verifying => "verifying",
        };
        emit(p.received, p.total, stage, None);
    })
    .await;
    state.downloads.lock().unwrap().remove(&id);
    match result {
        Ok(m) => {
            emit(m.size, m.size, "done", None);
            Ok(())
        }
        Err(e) => {
            emit(0, 0, "error", Some(e.to_string()));
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub fn ai_cancel_download(state: State<'_, AiState>, id: String) {
    if let Some(flag) = state.downloads.lock().unwrap().get(&id) {
        flag.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn ai_remove(state: State<'_, AiState>, id: String) -> Result<(), String> {
    let mut active = state.active.lock().unwrap();
    if active.as_deref() == Some(id.as_str()) {
        *active = None;
        #[cfg(feature = "llama")]
        if let Some(rt) = state.runtime.lock().unwrap().as_mut() {
            rt.unload();
        }
    }
    state.store.remove(&id).map_err(|e| e.to_string())
}

/// Choose the model used for rewriting. It is loaded the first time it's needed, so choosing a
/// model doesn't use memory until the writer actually rewrites something.
#[tauri::command]
pub fn ai_activate(state: State<'_, AiState>, id: String) -> Result<(), String> {
    support()?;
    if state.store.installed(&id).is_none() {
        return Err("That model isn't downloaded yet.".into());
    }
    let mut active = state.active.lock().unwrap();
    if active.as_deref() != Some(id.as_str()) {
        #[cfg(feature = "llama")]
        if let Some(rt) = state.runtime.lock().unwrap().as_mut() {
            rt.unload();
        }
        *active = Some(id);
    }
    Ok(())
}

#[tauri::command]
pub async fn ai_generate(app: AppHandle, prompt: String, params: GenParams, on_token: Channel<String>) -> Result<String, String> {
    support()?;
    #[cfg(feature = "llama")]
    {
        let state = app.state::<AiState>();
        let id = state.active.lock().unwrap().clone().ok_or("Choose a model in Settings first.")?;
        let (_, path) = state.store.installed(&id).ok_or("The chosen model's file is missing. Download it again in Settings.")?;
        state.stop.store(false, Ordering::Relaxed);
        let app2 = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let state = app2.state::<AiState>();
            let mut guard = state.runtime.lock().unwrap();
            if guard.is_none() {
                *guard = Some(Runtime::new().map_err(|e| e.to_string())?);
            }
            let rt = guard.as_mut().expect("initialised above");
            rt.load(&id, &path).map_err(|e| e.to_string())?;
            rt.generate(&prompt, &params, &state.stop, |t| {
                let _ = on_token.send(t.to_string());
            })
            .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(feature = "llama"))]
    {
        let _ = (app, prompt, params, on_token);
        unreachable!("support() fails without the llama feature")
    }
}

#[tauri::command]
pub fn ai_stop(state: State<'_, AiState>) {
    state.stop.store(true, Ordering::Relaxed);
}

//! JNI bridge for Writiq's Android app (Kotlin class `app.writiq.engine.Native`).
//!
//! Everything crosses the boundary as strings (JSON for structured data); offsets are UTF-16
//! code units, which is what Kotlin strings use. Errors become `java.lang.RuntimeException`.
//! Long-running calls (download, generate) block, so the app calls them off the main thread.

use jni::JNIEnv;
use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jlong, jstring};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use writiq_ai::{catalog, download, store::Store};
use writiq_engine::{Config, Engine, api};

type Res<T> = Result<T, String>;

fn read(env: &mut JNIEnv, s: &JString) -> Res<String> {
    env.get_string(s).map(Into::into).map_err(|e| e.to_string())
}

fn out(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|j| j.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// Run `f`, turning errors and panics into a Java exception.
fn guard<T: Default>(env: &mut JNIEnv, f: impl FnOnce(&mut JNIEnv) -> Res<T>) -> T {
    let result = catch_unwind(AssertUnwindSafe(|| f(env)));
    let msg = match result {
        Ok(Ok(v)) => return v,
        Ok(Err(e)) => e,
        Err(p) => p
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "Writiq's engine stopped unexpectedly.".into()),
    };
    if !env.exception_check().unwrap_or(false) {
        let _ = env.throw_new("java/lang/RuntimeException", msg);
    }
    T::default()
}

fn string_result(env: &mut JNIEnv, f: impl FnOnce(&mut JNIEnv) -> Res<String>) -> jstring {
    let s: String = guard(env, f);
    out(env, &s)
}

// ---- writing engine ---------------------------------------------------------------------------

fn engine<'a>(h: jlong) -> Res<&'a Mutex<Engine>> {
    if h == 0 {
        return Err("The engine isn't running.".into());
    }
    // SAFETY: `h` came from `engineNew` (Box::into_raw) and is freed only by `engineFree`.
    Ok(unsafe { &*(h as *const Mutex<Engine>) })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_engineNew(mut env: JNIEnv, _: JClass, config: JString) -> jlong {
    guard(&mut env, |env| {
        let cfg: Config = serde_json::from_str(&read(env, &config)?).map_err(|e| e.to_string())?;
        let e = Engine::new(cfg);
        Ok(Box::into_raw(Box::new(Mutex::new(e))) as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_engineFree(_: JNIEnv, _: JClass, h: jlong) {
    if h != 0 {
        // SAFETY: see `engine`; called once by the owner.
        drop(unsafe { Box::from_raw(h as *mut Mutex<Engine>) });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_engineSetConfig(mut env: JNIEnv, _: JClass, h: jlong, config: JString) {
    guard(&mut env, |env| {
        let cfg: Config = serde_json::from_str(&read(env, &config)?).map_err(|e| e.to_string())?;
        engine(h)?.lock().map_err(|e| e.to_string())?.set_config(cfg);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_engineCheck(mut env: JNIEnv, _: JClass, h: jlong, text: JString) -> jstring {
    string_result(&mut env, |env| {
        let text = read(env, &text)?;
        let result = engine(h)?.lock().map_err(|e| e.to_string())?.check(&text);
        serde_json::to_string(&result).map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_engineRules(mut env: JNIEnv, _: JClass, h: jlong) -> jstring {
    string_result(&mut env, |_| {
        let rules = engine(h)?.lock().map_err(|e| e.to_string())?.rules();
        serde_json::to_string(&rules).map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_version(mut env: JNIEnv, _: JClass) -> jstring {
    out(&mut env, &api::version())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_insights(mut env: JNIEnv, _: JClass, text: JString) -> jstring {
    string_result(&mut env, |env| api::insights(&read(env, &text)?))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_buildPrompt(
    mut env: JNIEnv,
    _: JClass,
    task: JString,
    text: JString,
    variety: JString,
) -> jstring {
    string_result(&mut env, |env| {
        let (task, text, variety) = (read(env, &task)?, read(env, &text)?, read(env, &variety)?);
        api::build_prompt(&task, &text, &variety)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_renderPrompt(mut env: JNIEnv, _: JClass, format: JString, prompt: JString) -> jstring {
    string_result(&mut env, |env| {
        let (format, prompt) = (read(env, &format)?, read(env, &prompt)?);
        api::render_prompt(&format, &prompt)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_cleanOutput(
    mut env: JNIEnv,
    _: JClass,
    task: JString,
    original: JString,
    raw: JString,
) -> jstring {
    string_result(&mut env, |env| {
        let (task, original, raw) = (read(env, &task)?, read(env, &original)?, read(env, &raw)?);
        api::clean_output(&task, &original, &raw)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_factCheck(
    mut env: JNIEnv,
    _: JClass,
    original: JString,
    rewrite: JString,
    mode: JString,
) -> jstring {
    string_result(&mut env, |env| {
        let (original, rewrite, mode) = (read(env, &original)?, read(env, &rewrite)?, read(env, &mode)?);
        api::fact_check(&original, &rewrite, &mode)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_diffWords(mut env: JNIEnv, _: JClass, old: JString, new: JString) -> jstring {
    string_result(&mut env, |env| {
        let (old, new) = (read(env, &old)?, read(env, &new)?);
        api::diff_words(&old, &new)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_chunks(mut env: JNIEnv, _: JClass, text: JString, max_chars: jlong) -> jstring {
    string_result(&mut env, |env| api::chunks(&read(env, &text)?, max_chars.max(200) as usize))
}

// ---- local AI ---------------------------------------------------------------------------------

struct Ai {
    store: Store,
    #[cfg(feature = "llama")]
    runtime: Mutex<Option<writiq_ai::runtime::Runtime>>,
    stop: AtomicBool,
    downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

fn ai<'a>(h: jlong) -> Res<&'a Ai> {
    if h == 0 {
        return Err("Local AI isn't set up.".into());
    }
    // SAFETY: `h` came from `aiNew` and lives for the app's lifetime.
    Ok(unsafe { &*(h as *const Ai) })
}

fn support() -> Res<()> {
    #[cfg(feature = "llama")]
    {
        writiq_ai::runtime::cpu_supported()
    }
    #[cfg(not(feature = "llama"))]
    {
        Err("Local AI needs a 64-bit phone. Checking still works fully.".into())
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiNew(mut env: JNIEnv, _: JClass, models_dir: JString) -> jlong {
    guard(&mut env, |env| {
        let dir = read(env, &models_dir)?;
        let store = Store::new(dir).map_err(|e| e.to_string())?;
        let ai = Ai {
            store,
            #[cfg(feature = "llama")]
            runtime: Mutex::new(None),
            stop: AtomicBool::new(false),
            downloads: Mutex::new(HashMap::new()),
        };
        Ok(Box::into_raw(Box::new(ai)) as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiStatus(mut env: JNIEnv, _: JClass, h: jlong) -> jstring {
    string_result(&mut env, |_| {
        let ai = ai(h)?;
        let downloading = ai.downloads.lock().map_err(|e| e.to_string())?;
        let models: Vec<serde_json::Value> = catalog::models()
            .into_iter()
            .map(|m| {
                let mut v = serde_json::to_value(&m).unwrap_or_default();
                v["installed"] = ai.store.installed(&m.id).is_some().into();
                v["downloading"] = downloading.contains_key(&m.id).into();
                v
            })
            .collect();
        let s = support();
        let status = serde_json::json!({
            "supported": s.is_ok(),
            "reason": s.err(),
            "models": models,
            "ramGb": writiq_ai::total_ram_gb(),
        });
        Ok(status.to_string())
    })
}

/// Download and verify a model. `progress` is a `app.writiq.engine.Progress` callback.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiDownload(mut env: JNIEnv, _: JClass, h: jlong, id: JString, progress: JObject) {
    guard(&mut env, |env| {
        let ai = ai(h)?;
        let id = read(env, &id)?;
        let entry = catalog::find(&id).ok_or("Unknown model.")?;
        let cancel = Arc::new(AtomicBool::new(false));
        ai.downloads.lock().map_err(|e| e.to_string())?.insert(id.clone(), cancel.clone());
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
        let result = rt.block_on(download::download(&entry, &ai.store, &cancel, |p| {
            let stage = match p.stage {
                download::Stage::Downloading => "downloading",
                download::Stage::Verifying => "verifying",
            };
            let _ = env.with_local_frame(4, |env| -> jni::errors::Result<()> {
                let s = env.new_string(stage)?;
                env.call_method(
                    &progress,
                    "onProgress",
                    "(JJLjava/lang/String;)V",
                    &[JValue::Long(p.received as i64), JValue::Long(p.total as i64), JValue::Object(&s)],
                )?;
                Ok(())
            });
        }));
        ai.downloads.lock().map_err(|e| e.to_string())?.remove(&id);
        result.map(|_| ()).map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiCancelDownload(mut env: JNIEnv, _: JClass, h: jlong, id: JString) {
    guard(&mut env, |env| {
        let id = read(env, &id)?;
        if let Some(flag) = ai(h)?.downloads.lock().map_err(|e| e.to_string())?.get(&id) {
            flag.store(true, Ordering::Relaxed);
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiRemove(mut env: JNIEnv, _: JClass, h: jlong, id: JString) {
    guard(&mut env, |env| {
        let id = read(env, &id)?;
        let ai = ai(h)?;
        #[cfg(feature = "llama")]
        if let Some(rt) = ai.runtime.lock().map_err(|e| e.to_string())?.as_mut() {
            if rt.loaded_id() == Some(id.as_str()) {
                rt.unload();
            }
        }
        ai.store.remove(&id).map_err(|e| e.to_string())
    })
}

/// Generate with model `id`, streaming text to `sink.onText(String)`. Returns the full text.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiGenerate(
    mut env: JNIEnv,
    _: JClass,
    h: jlong,
    id: JString,
    prompt: JString,
    params: JString,
    sink: JObject,
) -> jstring {
    string_result(&mut env, |env| {
        support()?;
        #[cfg(feature = "llama")]
        {
            let ai = ai(h)?;
            let (id, prompt, params) = (read(env, &id)?, read(env, &prompt)?, read(env, &params)?);
            let params: writiq_ai::runtime::GenParams = serde_json::from_str(&params).map_err(|e| e.to_string())?;
            let (_, path) = ai.store.installed(&id).ok_or("The model file is missing. Download it again in Settings.")?;
            let mut guard = ai.runtime.lock().map_err(|e| e.to_string())?;
            if guard.is_none() {
                *guard = Some(writiq_ai::runtime::Runtime::new().map_err(|e| e.to_string())?);
            }
            let rt = guard.as_mut().expect("initialised above");
            rt.load(&id, &path).map_err(|e| e.to_string())?;
            ai.stop.store(false, Ordering::Relaxed);
            rt.generate(&prompt, &params, &ai.stop, |t| {
                let _ = env.with_local_frame(4, |env| -> jni::errors::Result<()> {
                    let s = env.new_string(t)?;
                    env.call_method(&sink, "onText", "(Ljava/lang/String;)V", &[JValue::Object(&s)])?;
                    Ok(())
                });
            })
            .map_err(|e| e.to_string())
        }
        #[cfg(not(feature = "llama"))]
        {
            let _ = (env, h, id, prompt, params, sink);
            unreachable!()
        }
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiStop(mut env: JNIEnv, _: JClass, h: jlong) {
    guard(&mut env, |_| {
        ai(h)?.stop.store(true, Ordering::Relaxed);
        Ok(())
    })
}

/// Free the loaded model's memory (for example when the app goes to the background).
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_writiq_engine_Native_aiUnload(mut env: JNIEnv, _: JClass, h: jlong) {
    guard(&mut env, |_| {
        #[cfg(feature = "llama")]
        if let Some(rt) = ai(h)?.runtime.lock().map_err(|e| e.to_string())?.as_mut() {
            rt.unload();
        }
        #[cfg(not(feature = "llama"))]
        let _ = h;
        Ok(())
    })
}

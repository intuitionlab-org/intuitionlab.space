//! C ABI around one backend instance.
//!
//! `intuitionlab_start` initializes the backend and brings up the embedded HTTP
//! interface internally. After startup, the same backend handle can be used for:
//! - direct FFI calls
//! - REST API
//! - embedded formal HTTP service exposure when enabled
//!
//! This crate is a host integration layer. It should call `core::AppBackend`
//! directly instead of round-tripping through HTTP.
//!
//! `panic = "abort"` in release, so panics never unwind across FFI.

use intuitionlab_core::{AppBackend, BackendConfig};
use intuitionlab_http::HttpServeConfig;
use serde::Serialize;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use tokio::sync::oneshot;

struct BackendInner {
    runtime: Mutex<tokio::runtime::Runtime>,
    backend: AppBackend,
}

pub struct BackendHandle {
    inner: Arc<BackendInner>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    thread_handle: Option<thread::JoinHandle<()>>,
}

static LAST_ERROR: Mutex<Option<CString>> = Mutex::new(None);

fn clear_last_error() {
    if let Ok(mut g) = LAST_ERROR.lock() {
        *g = None;
    }
}

fn set_last_error(msg: String) {
    if let Ok(mut g) = LAST_ERROR.lock() {
        *g = CString::new(msg).ok();
    }
}

fn config_from_c(data_dir: *const c_char) -> BackendConfig {
    let data_dir = if data_dir.is_null() {
        PathBuf::from("./data")
    } else {
        PathBuf::from(
            unsafe { CStr::from_ptr(data_dir) }
                .to_string_lossy()
                .into_owned(),
        )
    };
    BackendConfig {
        data_dir,
        log_level: "info".to_string(),
    }
}

fn runtime_builder() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct JsonEnvelope<T> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonError>,
}

#[derive(Serialize)]
struct JsonError {
    code: String,
    message: String,
}

fn json_string_ptr<T: Serialize>(value: &T) -> *mut c_char {
    match serde_json::to_string(value) {
        Ok(json) => CString::new(json)
            .expect("serde_json never emits interior NUL bytes")
            .into_raw(),
        Err(err) => CString::new(format!(
            "{{\"ok\":false,\"error\":{{\"code\":\"serialize\",\"message\":\"{}\"}}}}",
            err
        ))
        .expect("static fallback json has no interior NUL bytes")
        .into_raw(),
    }
}

fn json_ok<T: Serialize>(data: T) -> *mut c_char {
    json_string_ptr(&JsonEnvelope {
        ok: true,
        data: Some(data),
        error: None::<JsonError>,
    })
}

fn json_err(code: &str, message: impl Into<String>) -> *mut c_char {
    json_string_ptr(&JsonEnvelope::<serde_json::Value> {
        ok: false,
        data: None,
        error: Some(JsonError {
            code: code.to_string(),
            message: message.into(),
        }),
    })
}

fn parse_c_string(ptr: *const c_char, field: &str) -> Result<String, *mut c_char> {
    if ptr.is_null() {
        return Err(json_err("null_ptr", format!("{field} is null")));
    }

    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map(|s| s.to_owned())
        .map_err(|_| json_err("utf8", format!("{field} is not valid UTF-8")))
}

/// 返回最近一次错误信息；无错误时返回 NULL。
/// 指针在下次 API 调用前有效，只读。
#[no_mangle]
pub extern "C" fn intuitionlab_last_error_message() -> *const c_char {
    if let Ok(guard) = LAST_ERROR.lock() {
        return guard
            .as_ref()
            .map(|cstr| cstr.as_ptr())
            .unwrap_or(std::ptr::null());
    }
    std::ptr::null()
}

fn start_http_server_thread(
    inner: Arc<BackendInner>,
    config: HttpServeConfig,
) -> Result<(oneshot::Sender<()>, thread::JoinHandle<()>), String> {
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);
    let backend = inner.backend.clone();

    let thread_handle = thread::spawn(move || {
        let rt = match runtime_builder() {
            Ok(rt) => rt,
            Err(err) => {
                let _ = ready_tx.send(Err(err));
                return;
            }
        };

        rt.block_on(async move {
            let router = intuitionlab_http::build_router_with_backend(backend);
            let listener =
                match tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await {
                    Ok(listener) => listener,
                    Err(err) => {
                        let _ = ready_tx.send(Err(err.to_string()));
                        return;
                    }
                };

            let _ = ready_tx.send(Ok(()));

            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async {
                    let _ = shutdown_rx.await;
                })
                .await;
        });
    });

    match ready_rx.recv() {
        Ok(Ok(())) => Ok((shutdown_tx, thread_handle)),
        Ok(Err(err)) => {
            let _ = thread_handle.join();
            Err(err)
        }
        Err(err) => {
            let _ = thread_handle.join();
            Err(format!("server startup channel failed: {err}"))
        }
    }
}

/// 打开 backend handle，并在内部准备运行时。
/// 成功后，同一 handle 可用于直调 FFI，以及按需暴露正式 HTTP API。
/// 返回 NULL 表示初始化失败，通过 intuitionlab_last_error_message() 获取原因。
#[no_mangle]
pub extern "C" fn intuitionlab_backend_open(
    port: u16,
    data_dir: *const c_char,
) -> *mut BackendHandle {
    clear_last_error();
    let backend_config = config_from_c(data_dir);
    let http_config = HttpServeConfig {
        port,
        host: "0.0.0.0".to_string(),
    };
    intuitionlab_core::init_tracing(&backend_config.log_level).ok();

    let rt = match runtime_builder() {
        Ok(rt) => rt,
        Err(err) => {
            set_last_error(err);
            return std::ptr::null_mut();
        }
    };

    let backend = match rt.block_on(AppBackend::boot(backend_config.clone())) {
        Ok(backend) => backend,
        Err(err) => {
            set_last_error(err.to_string());
            return std::ptr::null_mut();
        }
    };

    let inner = Arc::new(BackendInner {
        runtime: Mutex::new(rt),
        backend,
    });

    let (shutdown_tx, thread_handle) =
        match start_http_server_thread(Arc::clone(&inner), http_config) {
            Ok(parts) => parts,
            Err(err) => {
                set_last_error(err);
                return std::ptr::null_mut();
            }
        };

    Box::into_raw(Box::new(BackendHandle {
        inner,
        shutdown_tx: Some(shutdown_tx),
        thread_handle: Some(thread_handle),
    }))
}

#[no_mangle]
pub extern "C" fn intuitionlab_start(port: u16, data_dir: *const c_char) -> *mut BackendHandle {
    intuitionlab_backend_open(port, data_dir)
}

#[no_mangle]
pub extern "C" fn intuitionlab_backend_close(backend: *mut BackendHandle) {
    if backend.is_null() {
        return;
    }
    unsafe {
        let mut boxed = Box::from_raw(backend);
        if let Some(tx) = boxed.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(thread_handle) = boxed.thread_handle.take() {
            let _ = thread_handle.join();
        }
    }
}

#[no_mangle]
pub extern "C" fn intuitionlab_stop(backend: *mut BackendHandle) {
    intuitionlab_backend_close(backend);
}

#[no_mangle]
pub extern "C" fn intuitionlab_list_insights_json(backend: *mut BackendHandle) -> *mut c_char {
    if backend.is_null() {
        return json_err("null_backend", "backend is null");
    }

    let backend = unsafe { &*backend };
    let runtime = match backend.inner.runtime.lock() {
        Ok(runtime) => runtime,
        Err(_) => return json_err("lock", "runtime mutex poisoned"),
    };

    match runtime.block_on(backend.inner.backend.list_insights()) {
        Ok(data) => json_ok(data),
        Err(err) => json_err("app_error", err.to_string()),
    }
}

#[no_mangle]
pub extern "C" fn intuitionlab_get_insight_json(
    backend: *mut BackendHandle,
    id: *const c_char,
) -> *mut c_char {
    if backend.is_null() {
        return json_err("null_backend", "backend is null");
    }

    let id = match parse_c_string(id, "id") {
        Ok(id) => id,
        Err(err_json) => return err_json,
    };

    let backend = unsafe { &*backend };
    let runtime = match backend.inner.runtime.lock() {
        Ok(runtime) => runtime,
        Err(_) => return json_err("lock", "runtime mutex poisoned"),
    };

    match runtime.block_on(backend.inner.backend.get_insight(&id)) {
        Ok(data) => json_ok(data),
        Err(err) => json_err("app_error", err.to_string()),
    }
}

#[no_mangle]
pub extern "C" fn intuitionlab_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

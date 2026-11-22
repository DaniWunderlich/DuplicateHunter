pub mod service;

use dh_app::ViewOptions;
use dh_runtime::locale::Language;
use service::{Controller, Request};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

type Shared = Arc<Mutex<Controller>>;

#[tauri::command]
fn desktop_environment() -> serde_json::Value {
    serde_json::json!({"default_roots": [dh_runtime::sandbox::fixture_roots()[0].to_string_lossy()]})
}

async fn access<T: Send + 'static>(
    state: Shared,
    operation: impl FnOnce(&mut Controller) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut controller = state.lock().map_err(|_| "Desktop state unavailable")?;
        operation(&mut controller)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn desktop_status(state: tauri::State<'_, Shared>) -> Result<serde_json::Value, String> {
    access(state.inner().clone(), |c| service::wire(&c.status())).await
}
#[tauri::command]
async fn start_scan(state: tauri::State<'_, Shared>, request: Request) -> Result<(), String> {
    access(state.inner().clone(), move |c| c.start(request)).await
}
#[tauri::command]
async fn load_report(state: tauri::State<'_, Shared>, language: Language) -> Result<(), String> {
    access(state.inner().clone(), move |c| c.load(language)).await
}
#[tauri::command]
async fn cancel_scan(state: tauri::State<'_, Shared>) -> Result<(), String> {
    access(state.inner().clone(), |c| {
        c.cancel();
        Ok(())
    })
    .await
}
#[tauri::command]
async fn analysis_view(
    state: tauri::State<'_, Shared>,
    options: ViewOptions,
) -> Result<serde_json::Value, String> {
    access(state.inner().clone(), move |c| {
        service::wire(&c.view(options)?)
    })
    .await
}
#[tauri::command]
async fn analysis_directories(
    state: tauri::State<'_, Shared>,
) -> Result<serde_json::Value, String> {
    access(state.inner().clone(), |c| service::wire(&c.directories()?)).await
}
#[tauri::command]
async fn update_analysis(
    state: tauri::State<'_, Shared>,
    change: serde_json::Value,
    options: ViewOptions,
) -> Result<serde_json::Value, String> {
    access(state.inner().clone(), move |c| {
        service::wire(&c.update(change, options)?)
    })
    .await
}

pub fn run() {
    // Refuse execution before creating any native application data on the host.
    if let Err(error) = dh_runtime::sandbox::ensure(Language::De) {
        eprintln!("{error}");
        std::process::exit(2);
    }
    let state: Shared = Arc::new(Mutex::new(Controller::new(
        dh_runtime::sandbox::state_base().join("desktop.sqlite"),
    )));
    tauri::Builder::default()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            desktop_environment,
            desktop_status,
            start_scan,
            load_report,
            cancel_scan,
            analysis_view,
            analysis_directories,
            update_analysis
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            std::thread::Builder::new()
                .name("desktop-progress".into())
                .spawn(move || {
                    loop {
                        std::thread::sleep(std::time::Duration::from_millis(80));
                        if handle.webview_windows().is_empty() {
                            break;
                        }
                        let (status, close) = {
                            let Ok(mut controller) = state.lock() else {
                                break;
                            };
                            if !controller.poll() {
                                continue;
                            }
                            (controller.status(), controller.ready_to_close())
                        };
                        if let Ok(value) = service::wire(&status) {
                            let _ = handle.emit("desktop-progress", value);
                        }
                        if close && let Some(window) = handle.get_webview_window("main") {
                            let _ = window.close();
                        }
                    }
                })?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<Shared>();
                if let Ok(mut controller) = state.lock()
                    && !controller.request_close()
                {
                    api.prevent_close();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Desktop runtime failed");
}

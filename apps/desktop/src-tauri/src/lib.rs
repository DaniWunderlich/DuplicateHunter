pub mod service;

use dh_app::ViewOptions;
use dh_runtime::locale::Language;
use service::{Controller, Request};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

type Shared = Arc<Mutex<Controller>>;

#[tauri::command]
async fn explorer_columns(
    columns: Option<dh_app::ExplorerColumns>,
) -> Result<dh_app::ExplorerColumns, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(columns) = columns {
            dh_runtime::paths::save_explorer_columns(&columns).map_err(|e| e.to_string())?;
        }
        dh_runtime::paths::explorer_columns().map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn mounted_sources() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        dh_runtime::paths::sources()
            .map_err(|e| e.to_string())
            .and_then(|sources| service::wire(&sources))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn explorer_view(
    state: tauri::State<'_, Shared>,
    options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    access(state.inner().clone(), move |c| {
        c.explorer(options).and_then(|view| service::wire(&view))
    })
    .await
}

#[tauri::command]
async fn file_path_action(
    state: tauri::State<'_, Shared>,
    file_id: String,
    action: dh_runtime::paths::PathAction,
) -> Result<(), String> {
    let path = access(state.inner().clone(), move |c| {
        c.file_path(file_id.parse().map_err(|_| "Invalid file ID")?)
    })
    .await?;
    tauri::async_runtime::spawn_blocking(move || {
        dh_runtime::paths::act(&path, action).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn desktop_environment() -> serde_json::Value {
    serde_json::json!({"default_roots": dh_runtime::sandbox::default_roots(),
        "native": dh_runtime::native::enabled(), "database": desktop_database()})
}

fn desktop_database() -> std::path::PathBuf {
    if dh_runtime::native::enabled() {
        dh_runtime::sandbox::default_database()
    } else {
        dh_runtime::sandbox::state_base().join("desktop.sqlite")
    }
}

#[tauri::command]
async fn choose_scan_directories(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    if !dh_runtime::native::enabled() {
        return Err("Folder selection requires the native application build".into());
    }
    #[cfg(feature = "native-app")]
    {
        use tauri_plugin_dialog::DialogExt;
        tauri::async_runtime::spawn_blocking(move || {
            app.dialog()
                .file()
                .blocking_pick_folders()
                .unwrap_or_default()
                .into_iter()
                .map(|p| {
                    p.into_path().map_err(|e| e.to_string()).and_then(|p| {
                        p.into_os_string()
                            .into_string()
                            .map_err(|_| "This path cannot be entered as text".to_string())
                    })
                })
                .collect()
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(feature = "native-app"))]
    {
        let _ = app;
        Err("Folder selection requires the native application build".into())
    }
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
    let state: Shared = Arc::new(Mutex::new(Controller::new(desktop_database())));
    let builder = tauri::Builder::default();
    #[cfg(feature = "native-app")]
    let builder = if dh_runtime::native::enabled() {
        builder.plugin(tauri_plugin_dialog::init())
    } else {
        builder
    };
    builder
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            explorer_columns,
            mounted_sources,
            explorer_view,
            file_path_action,
            desktop_environment,
            choose_scan_directories,
            desktop_status,
            start_scan,
            load_report,
            cancel_scan,
            analysis_view,
            analysis_directories,
            update_analysis
        ])
        .setup(move |app| {
            let window =
                tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?;
            // Elevated hosted runners cannot pass WebView2 debugging switches
            // through environment variables on Runtime 150+. Use the native API
            // only in the guarded, disposable Windows test build.
            #[cfg(all(windows, feature = "hosted-windows-tests"))]
            let window = window
                .data_directory(dh_runtime::sandbox::state_base().join("webview"))
                .additional_browser_args(
                    "--remote-debugging-address=127.0.0.1 --remote-debugging-port=9222",
                );
            let window = if dh_runtime::native::enabled() {
                // Keep active webview data beside reports so the same scan exclusion covers both.
                dh_runtime::sandbox::database_path(&desktop_database(), true, Language::De)
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
                window.data_directory(dh_runtime::sandbox::state_base().join("webview"))
            } else {
                window
            };
            window.build()?;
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

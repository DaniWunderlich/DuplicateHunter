//! Container-only stdio adapter for browser tests. Never starts a web service.
use dh_app::ViewOptions;
use dh_runtime::locale::Language;
use duplicate_hunter_desktop::service::{Controller, Request, wire};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn main() {
    dh_runtime::sandbox::ensure(Language::De).expect("Test harness requires Docker sandbox");
    let mut controller = Controller::new("/workspace/state/browser.sqlite".into());
    for line in io::stdin().lock().lines() {
        let result = line.map_err(|e| e.to_string()).and_then(|line| {
            let request: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
            controller.poll();
            let args = &request["args"];
            let options = || {
                serde_json::from_value::<ViewOptions>(args["options"].clone())
                    .map_err(|e| e.to_string())
            };
            match request["command"].as_str().unwrap_or("") {
                "desktop_environment" => Ok(json!({"default_roots":dh_runtime::sandbox::default_roots(),"native":false,"database":"/workspace/state/browser.sqlite"})),
                "reset" => {
                    controller.cancel();
                    while controller.status().busy {
                        controller.poll();
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    controller = Controller::new("/workspace/state/browser.sqlite".into());
                    Ok(Value::Null)
                }
                "desktop_status" => wire(&controller.status()),
                "mounted_sources" => wire(&dh_runtime::paths::sources().map_err(|e| e.to_string())?),
                "explorer_columns" => {
                    if !args["columns"].is_null() {
                        let columns: dh_app::ExplorerColumns = serde_json::from_value(args["columns"].clone()).map_err(|e| e.to_string())?;
                        dh_runtime::paths::save_explorer_columns(&columns).map_err(|e| e.to_string())?;
                    }
                    wire(&dh_runtime::paths::explorer_columns().map_err(|e| e.to_string())?)
                }
                "explorer_view" => wire(&controller.explorer(args["options"].clone())?),
                "file_path_action" => Err("Path actions require the native application".into()),
                "start_scan" => {
                    let request: Request = serde_json::from_value(args["request"].clone())
                        .map_err(|e| e.to_string())?;
                    controller.start(request)?;
                    Ok(Value::Null)
                }
                "load_report" => {
                    let language: Language = serde_json::from_value(args["language"].clone())
                        .map_err(|e| e.to_string())?;
                    controller.load(language)?;
                    Ok(Value::Null)
                }
                "cancel_scan" => {
                    controller.cancel();
                    Ok(Value::Null)
                }
                "analysis_view" => wire(&controller.view(options()?)?),
                "analysis_directories" => wire(&controller.directories()?),
                "update_analysis" => wire(&controller.update(args["change"].clone(), options()?)?),
                _ => Err("Unknown test command".into()),
            }
        });
        let response = match result {
            Ok(value) => json!({"value": value}),
            Err(error) => json!({"error": error}),
        };
        println!("{response}");
        io::stdout().flush().expect("Test response flush");
    }
}

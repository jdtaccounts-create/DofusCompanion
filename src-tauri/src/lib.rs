mod app_manager;
mod applications;
mod dofus_companion_sync;

use serde::Serialize;
use serde_json::Value;
use tauri::Emitter;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedDataStatus {
    data_directory: String,
    data_directory_exists: bool,
    catalog_available: bool,
    item_count: usize,
    recipe_count: usize,
    item_set_count: usize,
    sync_engine_available: bool,
}

fn object_len(value: Option<&Value>, key: &str) -> usize {
    value
        .and_then(|object| object.get(key))
        .and_then(Value::as_object)
        .map_or(0, |object| object.len())
}

#[tauri::command]
fn get_shared_data_status() -> Result<SharedDataStatus, String> {
    let data_dir = dofus_companion_sync::shared_data_dir()?;
    let catalog_path = data_dir.join("catalog").join("catalog.json");
    let engine_path = data_dir.join("sync").join("dofus-companion-sync.exe");
    let catalog = if catalog_path.is_file() {
        let bytes = std::fs::read(&catalog_path).map_err(|error| error.to_string())?;
        Some(serde_json::from_slice::<Value>(&bytes).map_err(|error| error.to_string())?)
    } else {
        None
    };
    let complete = catalog
        .as_ref()
        .and_then(|value| value.get("metadata"))
        .and_then(|metadata| metadata.get("shared_sync_state"))
        .and_then(Value::as_str)
        == Some("complete");

    Ok(SharedDataStatus {
        data_directory: data_dir.to_string_lossy().to_string(),
        data_directory_exists: data_dir.is_dir(),
        catalog_available: complete,
        item_count: object_len(catalog.as_ref(), "items"),
        recipe_count: object_len(catalog.as_ref(), "recipes"),
        item_set_count: object_len(catalog.as_ref(), "itemSets"),
        sync_engine_available: engine_path.is_file(),
    })
}

#[tauri::command]
async fn run_shared_sync_engine(app: tauri::AppHandle) -> Result<(), String> {
    let engine = dofus_companion_sync::ensure_engine(&app).await?;
    tauri::async_runtime::spawn_blocking(move || {
        dofus_companion_sync::run_engine(engine, "DofusCompanion".to_string(), false, move |line| {
            let _ = app.emit("shared-sync-event", line);
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_shared_data_status,
            run_shared_sync_engine,
            app_manager::get_application_statuses,
            app_manager::get_application_running_states,
            app_manager::install_application,
            app_manager::download_application_update,
            app_manager::install_downloaded_application,
            app_manager::launch_application
        ])
        .run(tauri::generate_context!())
        .expect("error while running DofusCompanion");
}

mod inventory;
mod status;
use tauri::Manager;

#[tauri::command]
async fn devices(
    app: tauri::AppHandle,
    action: String,
    arg: String,
) -> Result<serde_json::Value, &'static str> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Private storage unavailable.")?;
    tauri::async_runtime::spawn_blocking(move || latilume_lan::execute(&dir, &action, &arg))
        .await
        .map_err(|_| "Device service unavailable.")?
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("status") {
        println!(
            "{}",
            serde_json::to_string(&status::snapshot(false)).unwrap()
        );
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            status::snapshot,
            devices,
            inventory::inspect
        ])
        .run(tauri::generate_context!())
        .expect("Latilume could not start");
}

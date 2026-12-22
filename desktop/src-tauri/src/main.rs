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
    tauri::async_runtime::spawn_blocking(move || {
        if action == "share" {
            return Err("Use Android to share files.");
        }
        let arg = if matches!(action.as_str(), "choose" | "ftp_folder" | "native_share") {
            let output = std::process::Command::new("zenity")
                .args([
                    "--file-selection",
                    "--directory",
                    "--title=Allow Latilume to manage this folder",
                ])
                .output()
                .map_err(|_| "Install Zenity for folder selection.")?;
            if !output.status.success() {
                return Err("Selection cancelled.");
            }
            let selected =
                String::from_utf8(output.stdout).map_err(|_| "Use a UTF-8 folder name.")?;
            let path =
                std::path::Path::new(selected.strip_suffix('\n').ok_or("Invalid selection.")?)
                    .canonicalize()
                    .map_err(|_| "Folder unavailable.")?;
            let private = dir
                .canonicalize()
                .map_err(|_| "Private storage unavailable.")?;
            if path.starts_with(&private) || private.starts_with(&path) {
                return Err("Choose a folder outside Latilume private storage.");
            }
            let selected = path.to_str().ok_or("Invalid selection.")?;
            let mut options: serde_json::Value =
                serde_json::from_str(&arg).map_err(|_| "Invalid selection.")?;
            if !options.is_object() {
                return Err("Invalid selection.");
            }
            options["path"] = serde_json::json!(selected);
            options.to_string()
        } else {
            arg
        };
        latilume_lan::execute(&dir, &action, &arg)
    })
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

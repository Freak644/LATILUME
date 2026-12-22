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
        let arg = if action == "choose" {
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
            path.to_str().ok_or("Invalid selection.")?.to_owned()
        } else {
            arg
        };
        latilume_lan::execute(&dir, &action, &arg)
    })
    .await
    .map_err(|_| "Device service unavailable.")?
}

#[tauri::command]
async fn connector(request: serde_json::Value) -> Result<serde_json::Value, &'static str> {
    use std::process::{Command, Stdio};
    tauri::async_runtime::spawn_blocking(move || {
        let mut child = Command::new("/usr/bin/python3")
            .args(["-I", "-c", include_str!("connector.py")])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Python unavailable.")?;
        serde_json::to_writer(child.stdin.take().ok_or("Input unavailable.")?, &request)
            .map_err(|_| "Connector unavailable.")?;
        let result = child.wait_with_output().map_err(|_| "Connector stopped.")?;
        serde_json::from_slice(&result.stdout)
            .map_err(|_| "Check the python3-paramiko and zenity packages.")
    })
    .await
    .map_err(|_| "Connector unavailable.")?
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
            connector,
            inventory::inspect
        ])
        .run(tauri::generate_context!())
        .expect("Latilume could not start");
}

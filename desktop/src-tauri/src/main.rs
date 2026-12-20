mod status;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("status") {
        println!(
            "{}",
            serde_json::to_string(&status::snapshot(false)).unwrap()
        );
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![status::snapshot])
        .run(tauri::generate_context!())
        .expect("Latilume could not start");
}

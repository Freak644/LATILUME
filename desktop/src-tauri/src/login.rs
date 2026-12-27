use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;
use tauri::Manager;

const ENTRY: &str =
    "[Desktop Entry]\nType=Application\nName=Latilume\nExec=/usr/bin/latilume\nTerminal=false\n";
const UNAVAILABLE: &str = "Login settings unavailable. Check your desktop configuration directory.";

fn configure(dir: &Path, enabled: Option<bool>) -> Result<bool, &'static str> {
    let file = dir.join("org.latilume.desktop.desktop");
    let exists = match fs::read_to_string(&file) {
        Ok(contents) if contents == ENTRY => true,
        Ok(_) => return Err("An existing login entry is managed outside Latilume."),
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(_) => return Err(UNAVAILABLE),
    };
    match enabled {
        Some(true) if !exists => {
            fs::create_dir_all(dir).map_err(|_| UNAVAILABLE)?;
            let tmp = dir.join(format!(".latilume-login-{}", std::process::id()));
            let mut writer = fs::File::create_new(&tmp).map_err(|_| UNAVAILABLE)?;
            let result = writer
                .write_all(ENTRY.as_bytes())
                .and_then(|_| writer.sync_all())
                .and_then(|_| fs::hard_link(&tmp, &file));
            let cleanup = fs::remove_file(&tmp);
            result.and(cleanup).map_err(|_| UNAVAILABLE)?;
            Ok(true)
        }
        Some(false) if exists => {
            fs::remove_file(file).map_err(|_| UNAVAILABLE)?;
            Ok(false)
        }
        _ => Ok(exists),
    }
}

#[tauri::command]
pub fn launch_at_login(app: tauri::AppHandle, enabled: Option<bool>) -> Result<bool, &'static str> {
    if enabled == Some(true) && !Path::new("/usr/bin/latilume").is_file() {
        return Err("Install the Ubuntu package before enabling launch at login.");
    }
    let dir = app
        .path()
        .config_dir()
        .map_err(|_| UNAVAILABLE)?
        .join("autostart");
    configure(&dir, enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_entry_can_be_disabled_and_preserves_external_configuration() {
        let path = std::env::temp_dir().join(format!("latilume-login-test-{}", std::process::id()));
        assert!(!configure(&path, None).unwrap());
        assert!(configure(&path, Some(true)).unwrap());
        assert!(configure(&path, Some(true)).unwrap());
        assert!(!configure(&path, Some(false)).unwrap());
        let file = path.join("org.latilume.desktop.desktop");
        fs::write(&file, "existing").unwrap();
        assert!(configure(&path, Some(false)).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "existing");
        fs::remove_dir_all(path).unwrap();
    }
}

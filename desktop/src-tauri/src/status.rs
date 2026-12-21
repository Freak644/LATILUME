use serde::Serialize;
use std::{env, fs};

#[derive(Serialize, Debug, PartialEq)]
pub struct Space {
    pub(crate) available: u64,
    total: u64,
}

impl Space {
    fn from_blocks(available: u64, total: u64, unit: u64) -> Option<Self> {
        if total == 0 || unit == 0 || available > total {
            return None;
        }
        Some(Self {
            available: available.checked_mul(unit)?,
            total: total.checked_mul(unit)?,
        })
    }
}

#[derive(Serialize)]
pub struct Status {
    name: String,
    pub(crate) memory: Option<Space>,
    pub(crate) storage: Option<Space>,
}

fn memory(info: &str) -> Option<Space> {
    let field = |key| {
        let mut words = info
            .lines()
            .find_map(|line| line.strip_prefix(key))?
            .split_whitespace();
        let n = words.next()?.parse::<u64>().ok()?;
        (words.next()? == "kB").then_some(n)
    };
    Space::from_blocks(field("MemAvailable:")?, field("MemTotal:")?, 1024)
}

fn storage() -> Option<Space> {
    let disk = rustix::fs::statvfs(env::var_os("HOME")?).ok()?;
    Space::from_blocks(disk.f_bavail, disk.f_blocks, disk.f_frsize)
}

fn device_name(show: bool, read: impl FnOnce() -> Option<String>) -> String {
    show.then(read)
        .flatten()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "This computer".into())
}

#[tauri::command]
pub fn snapshot(show_name: bool) -> Status {
    Status {
        name: device_name(show_name, || {
            fs::read_to_string("/proc/sys/kernel/hostname").ok()
        }),
        memory: fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| memory(&s)),
        storage: storage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_by_default_and_on_error() {
        assert_eq!(
            device_name(false, || panic!("unexpected read")),
            "This computer"
        );
        assert_eq!(device_name(true, || None), "This computer");
        assert_eq!(device_name(true, || Some("Fixture\n".into())), "Fixture");
    }

    #[test]
    fn memory_is_in_bytes_and_zero_free_is_valid() {
        assert_eq!(
            memory("MemTotal: 1024 kB\nMemAvailable: 0 kB"),
            Some(Space {
                available: 0,
                total: 1048576
            })
        );
    }

    #[test]
    fn invalid_resources_are_unavailable() {
        assert_eq!(memory("MemFree: 5 kB"), None);
        assert_eq!(memory("MemAvailable: 5 MB\nMemTotal: 8 kB"), None);
        assert_eq!(Space::from_blocks(2, 1, 1), None);
        assert_eq!(Space::from_blocks(0, 0, 1), None);
        assert_eq!(Space::from_blocks(1, u64::MAX, 1024), None);
    }
}

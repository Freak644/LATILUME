use serde_json::{json, Value};
use std::{fs, path::Path};

fn read(path: impl AsRef<Path>) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_owned()).filter(|s| !s.is_empty())
}

fn sensor(root: &str, kind: &str, field: &str) -> Option<String> {
    fs::read_dir(root).ok()?.flatten().find_map(|entry| {
        let dir = entry.path();
        if read(dir.join("type"))?.eq_ignore_ascii_case(kind) {
            read(dir.join(field))
        } else {
            None
        }
    })
}

fn link() -> Option<String> {
    let routes = read("/proc/net/route")?;
    let interface = routes.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let name = parts.next()?;
        (parts.next()? == "00000000").then_some(name)
    })?;
    let speed = read(Path::new("/sys/class/net").join(interface).join("speed"))?
        .parse::<u32>()
        .ok()
        .filter(|v| *v > 0 && *v != u32::MAX)?;
    Some(format!("{speed} Mbps link"))
}

#[tauri::command]
pub fn inspect(plan: Value) -> Value {
    let status = crate::status::snapshot(false);
    let available = |space: Option<crate::status::Space>| space.map(|s| s.available);
    let disk = available(status.storage);
    let memory = available(status.memory);
    let abi = std::env::consts::ARCH;
    let home = std::env::var_os("HOME");
    let writable = home.and_then(|p| {
        rustix::fs::access(
            p,
            rustix::fs::Access::WRITE_OK | rustix::fs::Access::EXEC_OK,
        )
        .ok()
        .map(|_| "Allowed")
    });
    let power = "/sys/class/power_supply";
    let thermal = sensor("/sys/class/thermal", "x86_pkg_temp", "temp")
        .and_then(|v| v.parse::<i32>().ok())
        .map(|v| format!("{} °C", v as f64 / 1000.0));
    let battery = sensor(power, "Battery", "capacity")
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|n| *n <= 100)
        .map(|n| format!("{n}%"));
    let os = read("/etc/os-release").and_then(|s| {
        s.lines().find_map(|line| {
            line.strip_prefix("PRETTY_NAME=")
                .map(|v| v.trim_matches('"').to_owned())
        })
    });
    json!({"abi":abi,"os":os,"cpu":std::thread::available_parallelism().ok().map(|v|v.get()),
        "disk":disk,"memory":memory,"permission":writable,"network":link(),
        "battery":battery,"charging":sensor(power,"Battery","status"),"thermal":thermal,
        "estimate":latilume_lan::planner::estimate(plan,abi,disk,memory)})
}

#[cfg(test)]
mod tests {
    #[test]
    fn live_local_preflight() {
        let data = super::inspect(
            serde_json::json!({"abi":"unsupported","download":"0","lan":"0",
            "scratch":"1","installed":"1","ram":"1","internet":"","local":""}),
        );
        assert_eq!(data["estimate"]["verdict"], "Blocked · Unsupported ABI");
        assert!(data["cpu"].as_u64().unwrap() > 0);
        assert!(data.get("name").is_none());
    }
}

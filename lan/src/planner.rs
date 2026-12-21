//! Offline planning only. Sizes use decimal MB and rates use decimal Mbps.
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Plan {
    abi: String,
    download: String,
    lan: String,
    scratch: String,
    installed: String,
    ram: String,
    internet: String,
    local: String,
}

fn number(text: &str) -> Option<u64> {
    text.parse().ok().filter(|n| *n <= 1_000_000_000)
}

fn duration(size: u64, speed: &str) -> Option<u64> {
    if size == 0 {
        return Some(0);
    }
    let rate = number(speed).filter(|n| *n > 0)?;
    Some((size * 8).div_ceil(rate))
}

pub fn estimate(input: Value, abi: &str, disk: Option<u64>, memory: Option<u64>) -> Option<Value> {
    let plan: Plan = serde_json::from_value(input).ok()?;
    let download = number(&plan.download)?;
    let lan = number(&plan.lan)?;
    let installed = number(&plan.installed).filter(|n| *n > 0)?;
    let ram = number(&plan.ram).filter(|n| *n > 0)?;
    for rate in [&plan.internet, &plan.local] {
        if !rate.is_empty() {
            number(rate).filter(|n| *n > 0)?;
        }
    }
    let peak = download + lan + number(&plan.scratch)? + installed;
    let seconds = duration(download, &plan.internet)
        .zip(duration(lan, &plan.local))
        .map(|(a, b)| a + b);
    let verdict = if abi.is_empty()
        || abi != plan.abi
        || !matches!(abi, "x86_64" | "x86" | "arm64-v8a" | "armeabi-v7a")
    {
        "Blocked · Unsupported ABI"
    } else if disk.is_some_and(|n| n < peak * 1_000_000) {
        "Blocked · Low storage"
    } else if memory.is_some_and(|n| n < ram * 1_000_000) {
        "Blocked · Low memory"
    } else if disk.is_none() || memory.is_none() {
        "Unknown · Missing capacity"
    } else {
        "Fits current capacity"
    };
    Some(
        json!({"verdict":verdict,"download":download,"lan":lan,"peak":peak,
        "installed":installed,"ram":ram,"seconds":seconds}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Value {
        json!({"abi":"x86_64","download":"3000","lan":"500","scratch":"500",
            "installed":"6000","ram":"100","internet":"80","local":"40"})
    }
    #[test]
    fn peak_and_transfer_bounds() {
        let check = |n| estimate(sample(), "x86_64", Some(n), Some(100_000_000)).unwrap();
        let fit = check(10_000_000_000);
        assert_eq!(fit["peak"], 10000);
        assert_eq!(fit["seconds"], 400);
        assert_eq!(fit["verdict"], "Fits current capacity");
        assert_eq!(check(9_999_999_999)["verdict"], "Blocked · Low storage");
        assert_eq!(duration(1, "100"), Some(1));
        assert_eq!(duration(0, ""), Some(0));
    }
    #[test]
    fn incompatible_missing_or_invalid() {
        let mut p = sample();
        assert_eq!(
            estimate(p.clone(), "x86", None, None).unwrap()["verdict"],
            "Blocked · Unsupported ABI"
        );
        assert_eq!(
            estimate(p.clone(), "x86_64", None, Some(0)).unwrap()["verdict"],
            "Blocked · Low memory"
        );
        p["internet"] = json!("");
        let unknown = estimate(p.clone(), "x86_64", None, None).unwrap();
        assert_eq!(unknown["verdict"], "Unknown · Missing capacity");
        assert!(unknown["seconds"].is_null());
        for bad in ["-1", "18446744073709551615", "0", "3.5", ""] {
            p["ram"] = json!(bad);
            assert!(estimate(p.clone(), "x86_64", None, None).is_none());
        }
    }
}

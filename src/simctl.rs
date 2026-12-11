use crate::models::{Device, DeviceEntry, DeviceSize, RawRuntime, Runtime, SimctlDevicesResponse};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn devices_dir() -> Result<PathBuf, Box<dyn Error>> {
    let home = dirs::home_dir().ok_or("Could not determine home directory")?;
    Ok(home.join("Library/Developer/CoreSimulator/Devices"))
}

pub fn list_devices() -> Result<Vec<Device>, Box<dyn Error>> {
    let stdout = run_simctl(&["list", "devices", "--json"])?;
    Ok(parse_devices_json(&stdout)?)
}

pub fn erase_device(udid: &str) -> Result<(), String> {
    run_simctl(&["erase", udid]).map(|_| ())
}

pub fn delete_device(udid: &str) -> Result<(), String> {
    run_simctl(&["delete", udid]).map(|_| ())
}

pub fn shutdown_device(udid: &str) -> Result<(), String> {
    run_simctl(&["shutdown", udid]).map(|_| ())
}

pub fn delete_unavailable() -> Result<(), String> {
    run_simctl(&["delete", "unavailable"]).map(|_| ())
}

pub fn list_runtimes() -> Result<Vec<Runtime>, Box<dyn Error>> {
    let stdout = run_simctl(&["runtime", "list", "-j"])?;
    Ok(parse_runtimes_json(&stdout)?)
}

pub fn delete_runtime(identifier: &str) -> Result<(), String> {
    run_simctl(&["runtime", "delete", identifier]).map(|_| ())
}

pub fn list_device_entries(
    devices_dir: &Path,
    sort_by_size: bool,
) -> Result<Vec<DeviceEntry>, Box<dyn Error>> {
    let devices = list_devices()?;
    let mut entries: Vec<DeviceEntry> = devices
        .into_iter()
        .map(|device| {
            let size = get_device_size(devices_dir, &device.udid);
            DeviceEntry { device, size }
        })
        .collect();

    if sort_by_size {
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.size.bytes().unwrap_or(0)));
    }

    Ok(entries)
}

pub fn get_device_size(devices_dir: &Path, udid: &str) -> DeviceSize {
    let path = devices_dir.join(udid);
    if !path.exists() {
        return DeviceSize::Missing;
    }

    let output = match Command::new("du").arg("-sk").arg(&path).output() {
        Ok(out) => out,
        Err(err) => return DeviceSize::Error(err.to_string()),
    };

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return DeviceSize::Error(err.trim().to_string());
    }

    match parse_du_kb(&output.stdout) {
        Some(bytes) => DeviceSize::Bytes(bytes),
        None => DeviceSize::Error("Unexpected du output".to_string()),
    }
}

pub fn parse_devices_json(bytes: &[u8]) -> Result<Vec<Device>, serde_json::Error> {
    let parsed: SimctlDevicesResponse = serde_json::from_slice(bytes)?;
    let devices = parsed
        .devices
        .into_iter()
        .flat_map(|(runtime, raw_devices)| {
            raw_devices.into_iter().map(move |raw| Device {
                name: raw.name,
                state: raw.state,
                udid: raw.udid,
                runtime: runtime.clone(),
                is_available: raw.is_available,
            })
        })
        .collect();
    Ok(devices)
}

pub fn parse_runtimes_json(bytes: &[u8]) -> Result<Vec<Runtime>, serde_json::Error> {
    let parsed: BTreeMap<String, RawRuntime> = serde_json::from_slice(bytes)?;
    let mut runtimes: Vec<Runtime> = parsed
        .into_iter()
        .map(|(key, raw)| Runtime {
            identifier: if raw.identifier.is_empty() {
                key
            } else {
                raw.identifier
            },
            build: raw.build,
            version: raw.version,
            platform_identifier: raw.platform_identifier,
            runtime_identifier: raw.runtime_identifier,
            state: raw.state,
            size_bytes: raw.size_bytes,
            deletable: raw.deletable,
            last_used_at: raw.last_used_at,
        })
        .collect();

    runtimes.sort_by_key(|rt| std::cmp::Reverse(rt.size_bytes));
    Ok(runtimes)
}

pub fn parse_du_kb(stdout: &[u8]) -> Option<u64> {
    String::from_utf8_lossy(stdout)
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()
        .map(|kb| kb.saturating_mul(1024))
}

fn run_simctl(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("xcrun")
        .arg("simctl")
        .args(args)
        .output()
        .map_err(|e| format!("Failed to execute `xcrun simctl`: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let msg = if stderr.is_empty() {
            format!("`xcrun simctl` exited with status {}", output.status)
        } else {
            stderr
        };
        return Err(msg);
    }

    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_simctl_json() {
        let json = br#"{
            "devices": {
                "com.apple.CoreSimulator.SimRuntime.iOS-18-0": [
                    {
                        "udid": "UDID-1",
                        "name": "iPhone 16 Pro",
                        "state": "Shutdown",
                        "deviceTypeIdentifier": "com.apple.CoreSimulator.SimDeviceType.iPhone-16-Pro",
                        "isAvailable": true
                    },
                    {
                        "udid": "UDID-2",
                        "name": "Legacy Device",
                        "state": "Shutdown",
                        "isAvailable": false
                    }
                ]
            }
        }"#;

        let devices = parse_devices_json(json).unwrap();
        assert_eq!(devices.len(), 2);

        assert_eq!(devices[0].name, "iPhone 16 Pro");
        assert_eq!(devices[0].udid, "UDID-1");
        assert_eq!(devices[0].short_runtime(), "iOS-18-0");
        assert_eq!(devices[0].display_state(), "Shutdown");
        assert!(devices[0].is_available);

        assert_eq!(devices[1].name, "Legacy Device");
        assert_eq!(devices[1].display_state(), "Unavailable");
        assert!(!devices[1].is_available);
    }

    #[test]
    fn parses_empty_devices_map() {
        let json = br#"{"devices": {}}"#;
        let devices = parse_devices_json(json).unwrap();
        assert!(devices.is_empty());
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(parse_devices_json(b"not json").is_err());
        assert!(parse_runtimes_json(b"not json").is_err());
    }

    #[test]
    fn parses_valid_runtimes_json_sorted_by_size() {
        let json = br#"{
            "RT-SMALL": {
                "build": "22A1",
                "deletable": false,
                "identifier": "RT-SMALL",
                "platformIdentifier": "com.apple.platform.watchsimulator",
                "sizeBytes": 2000000000,
                "state": "Ready",
                "version": "11.0"
            },
            "RT-BIG": {
                "build": "22B2",
                "deletable": true,
                "lastUsedAt": "2026-10-01T12:00:00Z",
                "platformIdentifier": "com.apple.platform.iphonesimulator",
                "runtimeIdentifier": "com.apple.CoreSimulator.SimRuntime.iOS-18-1",
                "sizeBytes": 8000000000,
                "state": "Ready",
                "version": "18.1"
            }
        }"#;

        let runtimes = parse_runtimes_json(json).unwrap();
        assert_eq!(runtimes.len(), 2);

        assert_eq!(runtimes[0].identifier, "RT-BIG");
        assert_eq!(runtimes[0].display_name(), "iOS 18.1");
        assert_eq!(runtimes[0].last_used_date(), "2026-10-01");
        assert!(runtimes[0].deletable);

        assert_eq!(runtimes[1].identifier, "RT-SMALL");
        assert_eq!(runtimes[1].display_name(), "watchOS 11.0");
        assert_eq!(runtimes[1].last_used_date(), "never");
        assert!(!runtimes[1].deletable);
    }

    #[test]
    fn parses_empty_runtimes_map() {
        let runtimes = parse_runtimes_json(br#"{}"#).unwrap();
        assert!(runtimes.is_empty());
    }

    #[test]
    fn parses_du_kb_first_token() {
        assert_eq!(
            parse_du_kb(b" 17408\t/Users/alex/Library/Developer/CoreSimulator/Devices/ABC\n"),
            Some(17408 * 1024)
        );
        assert_eq!(parse_du_kb(b"0\tABC\n"), Some(0));
        assert_eq!(parse_du_kb(b""), None);
        assert_eq!(parse_du_kb(b"bad\tABC\n"), None);
    }
}

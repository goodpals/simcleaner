use crate::models::{Device, SimctlDevicesResponse};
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

pub fn get_device_size(devices_dir: &Path, udid: &str) -> String {
    let path = devices_dir.join(udid);
    if !path.exists() {
        return "Directory not found".to_string();
    }

    let output = match Command::new("du").arg("-sh").arg(&path).output() {
        Ok(out) => out,
        Err(err) => return format!("Error: {err}"),
    };

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return format!("Error: {}", err.trim());
    }

    parse_du_output(&output.stdout)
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

pub fn parse_du_output(stdout: &[u8]) -> String {
    String::from_utf8_lossy(stdout)
        .split_whitespace()
        .next()
        .unwrap_or("Unknown")
        .to_string()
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
    }

    #[test]
    fn parses_du_output_first_token() {
        assert_eq!(
            parse_du_output(b" 1.2G\t/Users/alex/Library/Developer/CoreSimulator/Devices/ABC\n"),
            "1.2G"
        );
        assert_eq!(parse_du_output(b"17M\tABC\n"), "17M");
        assert_eq!(parse_du_output(b""), "Unknown");
    }
}

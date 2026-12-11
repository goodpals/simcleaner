use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
pub struct SimctlDevicesResponse {
    pub devices: BTreeMap<String, Vec<RawDevice>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawDevice {
    pub name: String,
    pub state: String,
    pub udid: String,
    #[serde(default = "default_true")]
    pub is_available: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    pub state: String,
    pub udid: String,
    pub runtime: String,
    pub is_available: bool,
}

impl Device {
    pub fn short_runtime(&self) -> &str {
        self.runtime.rsplit('.').next().unwrap_or(&self.runtime)
    }

    pub fn is_booted(&self) -> bool {
        self.state == "Booted"
    }

    pub fn display_state(&self) -> &str {
        if self.is_available {
            &self.state
        } else {
            "Unavailable"
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceSize {
    Bytes(u64),
    Missing,
    Error(String),
}

impl DeviceSize {
    pub fn bytes(&self) -> Option<u64> {
        match self {
            DeviceSize::Bytes(b) => Some(*b),
            DeviceSize::Missing | DeviceSize::Error(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceEntry {
    pub device: Device,
    pub size: DeviceSize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawRuntime {
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub build: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub platform_identifier: String,
    #[serde(default)]
    pub runtime_identifier: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub deletable: bool,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime {
    pub identifier: String,
    pub build: String,
    pub version: String,
    pub platform_identifier: String,
    pub runtime_identifier: String,
    pub state: String,
    pub size_bytes: u64,
    pub deletable: bool,
    pub last_used_at: Option<String>,
}

impl Runtime {
    pub fn display_name(&self) -> String {
        let platform = match self.platform_identifier.as_str() {
            "com.apple.platform.iphonesimulator" => Some("iOS"),
            "com.apple.platform.watchsimulator" => Some("watchOS"),
            "com.apple.platform.appletvsimulator" => Some("tvOS"),
            "com.apple.platform.xrsimulator" => Some("visionOS"),
            other if !other.is_empty() => other.rsplit('.').next(),
            _ => None,
        };

        if let Some(platform) = platform {
            if self.version.is_empty() {
                return platform.to_string();
            }
            return format!("{platform} {}", self.version);
        }

        if !self.runtime_identifier.is_empty() {
            return self
                .runtime_identifier
                .rsplit('.')
                .next()
                .unwrap_or(&self.runtime_identifier)
                .to_string();
        }

        self.identifier.clone()
    }

    pub fn last_used_date(&self) -> &str {
        self.last_used_at
            .as_deref()
            .and_then(|ts| ts.split('T').next())
            .filter(|s| !s.is_empty())
            .unwrap_or("never")
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.1}G", b / GB)
    } else if b >= MB {
        format!("{:.1}M", b / MB)
    } else if b >= KB {
        format!("{:.0}K", b / KB)
    } else {
        format!("{bytes}B")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Devices,
    Runtimes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Reset,
    Delete,
    Cancel,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_device(runtime: &str, state: &str, is_available: bool) -> Device {
        Device {
            name: "iPhone 17".to_string(),
            state: state.to_string(),
            udid: "ABC-123".to_string(),
            runtime: runtime.to_string(),
            is_available,
        }
    }

    fn sample_runtime() -> Runtime {
        Runtime {
            identifier: "UUID-1".to_string(),
            build: "22A3351".to_string(),
            version: "18.0".to_string(),
            platform_identifier: "com.apple.platform.iphonesimulator".to_string(),
            runtime_identifier: "com.apple.CoreSimulator.SimRuntime.iOS-18-0".to_string(),
            state: "Ready".to_string(),
            size_bytes: 7_800_000_000,
            deletable: true,
            last_used_at: Some("2026-11-01T10:20:30Z".to_string()),
        }
    }

    #[test]
    fn short_runtime_strips_prefix() {
        let dev = sample_device(
            "com.apple.CoreSimulator.SimRuntime.iOS-27-0",
            "Shutdown",
            true,
        );
        assert_eq!(dev.short_runtime(), "iOS-27-0");
    }

    #[test]
    fn short_runtime_handles_plain_name() {
        let dev = sample_device("iOS-27-0", "Shutdown", true);
        assert_eq!(dev.short_runtime(), "iOS-27-0");
    }

    #[test]
    fn is_booted_checks_state() {
        assert!(sample_device("iOS-27-0", "Booted", true).is_booted());
        assert!(!sample_device("iOS-27-0", "Shutdown", true).is_booted());
    }

    #[test]
    fn display_state_prefers_unavailable() {
        let avail = sample_device("iOS-27-0", "Shutdown", true);
        let unavail = sample_device("iOS-16-0", "Shutdown", false);
        assert_eq!(avail.display_state(), "Shutdown");
        assert_eq!(unavail.display_state(), "Unavailable");
    }

    #[test]
    fn runtime_display_name_formats_identifier_or_platform() {
        let rt = sample_runtime();
        assert_eq!(rt.display_name(), "iOS 18.0");

        let mut fallback = rt.clone();
        fallback.platform_identifier.clear();
        assert_eq!(fallback.display_name(), "iOS-18-0");
    }

    #[test]
    fn format_bytes_human_readable() {
        assert_eq!(format_bytes(512), "512B");
        assert_eq!(format_bytes(10 * 1024), "10K");
        assert_eq!(format_bytes(250 * 1024 * 1024), "250.0M");
        assert_eq!(format_bytes(7_516_192_768), "7.0G");
    }

    #[test]
    fn runtime_last_used_date_extracts_iso_date() {
        let mut rt = sample_runtime();
        assert_eq!(rt.last_used_date(), "2026-11-01");

        rt.last_used_at = None;
        assert_eq!(rt.last_used_date(), "never");
    }
}

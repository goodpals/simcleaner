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
    #[serde(default)]
    pub device_type_identifier: String,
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
    pub device_type: String,
    pub runtime: String,
    pub is_available: bool,
}

impl Device {
    pub fn short_runtime(&self) -> &str {
        self.runtime.rsplit('.').next().unwrap_or(&self.runtime)
    }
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

    fn sample_device(runtime: &str) -> Device {
        Device {
            name: "iPhone 17".to_string(),
            state: "Shutdown".to_string(),
            udid: "ABC-123".to_string(),
            device_type: "com.apple.CoreSimulator.SimDeviceType.iPhone-17".to_string(),
            runtime: runtime.to_string(),
            is_available: true,
        }
    }

    #[test]
    fn short_runtime_strips_prefix() {
        let dev = sample_device("com.apple.CoreSimulator.SimRuntime.iOS-27-0");
        assert_eq!(dev.short_runtime(), "iOS-27-0");
    }

    #[test]
    fn short_runtime_handles_plain_name() {
        let dev = sample_device("iOS-27-0");
        assert_eq!(dev.short_runtime(), "iOS-27-0");
    }
}

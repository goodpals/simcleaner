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

    #[test]
    fn short_runtime_strips_prefix() {
        let dev = sample_device("com.apple.CoreSimulator.SimRuntime.iOS-27-0", "Shutdown", true);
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
}

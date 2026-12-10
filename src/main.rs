use dialoguer::{MultiSelect, Select};
use owo_colors::OwoColorize;
use serde_json::Value;
use std::env;
use std::path::Path;
use std::process::Command;

enum Action {
    Reset,
    Delete,
    Cancel,
}

struct SimCleanerCLI {
    devices: Vec<Device>,
    victims: Vec<usize>,
}

#[derive(Debug)]
struct Device {
    name: String,
    state: String,
    udid: String,
    device_type: String,
    runtime: String,
}

impl SimCleanerCLI {
    fn new() -> Self {
        let mut cli = SimCleanerCLI {
            devices: Vec::new(),
            victims: Vec::new(),
        };
        cli.navigate_to_device_directory();
        cli.get_device_data();
        cli.get_target_devices();
        cli.print_selected_devices();

        match cli.prompt_action() {
            Some(Action::Reset) => {
                println!("\nDeleting device data:");
                cli.delete_device_data();
                println!("Recreating following devices:");
                cli.recreate_devices();
            }
            Some(Action::Delete) => {
                println!("\nDeleting device data:");
                cli.delete_device_data();
            }
            Some(Action::Cancel) | None => {
                println!("Cancelled.");
                std::process::exit(0);
            }
        }

        println!("Device data cleared. \nNew devices state:\n");
        cli.get_device_data();
        cli.list_devices();
        cli
    }

    fn navigate_to_device_directory(&self) {
        env::set_current_dir(
            dirs::home_dir()
                .unwrap()
                .join("Library/Developer/CoreSimulator/Devices/"),
        )
        .unwrap();
    }

    fn get_device_data(&mut self) {
        let output = Command::new("xcrun")
            .arg("simctl")
            .arg("list")
            .arg("devices")
            .arg("--json")
            .output()
            .expect("Failed to execute command");
        let devices_json: Value = serde_json::from_slice(&output.stdout).unwrap();
        self.devices = devices_json["devices"]
            .as_object()
            .unwrap()
            .iter()
            .flat_map(|(runtime, device_list)| {
                device_list
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(move |device| Device {
                        name: device["name"].as_str().unwrap().to_string(),
                        state: device["state"].as_str().unwrap().to_string(),
                        udid: device["udid"].as_str().unwrap().to_string(),
                        device_type: device["deviceTypeIdentifier"].as_str().unwrap().to_string(),
                        runtime: runtime.clone(),
                    })
            })
            .collect();
    }

    fn parse_runtime(&self, device_index: usize) -> String {
        self.devices[device_index]
            .runtime
            .split('.')
            .last()
            .unwrap()
            .to_string()
    }

    fn get_target_devices(&mut self) {
        let choices: Vec<(String, usize)> = self
            .devices
            .iter()
            .enumerate()
            .map(|(index, device)| {
                let size = self.get_device_image_size(&device.udid);
                let runtime = self.parse_runtime(index);
                (
                    format!(
                        "{:<30} {:<15} {:<10} {}",
                        device.name, runtime, device.state, size
                    ),
                    index,
                )
            })
            .collect();

        let selections = MultiSelect::new()
            .with_prompt(
                "[↑↓] navigate, [space] un/select, [enter] submit, [q] quit"
                    .blue()
                    .to_string(),
            )
            .items(
                &choices
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>(),
            )
            .report(false)
            .interact_opt()
            .unwrap();

        match selections {
            Some(sel) => {
                self.victims = sel.iter().map(|&i| choices[i].1).collect();
                if self.victims.is_empty() {
                    std::process::exit(0);
                }
            }
            None => {
                // Pressed `q`/`esc` - built in to interact_opt()
                std::process::exit(0);
            }
        }
    }

    fn print_selected_devices(&self) {
        println!("\nSelected {} device(s):", self.victims.len());
        for &index in &self.victims {
            println!(
                "  • {:<30} {:<15} {}",
                self.devices[index].name,
                self.parse_runtime(index),
                self.devices[index].state,
            );
        }
        println!();
    }

    fn prompt_action(&self) -> Option<Action> {
        let options = [
            "Reset to default (delete & recreate)",
            "Delete permanently",
            "Cancel",
        ];
        let selection = Select::new()
            .with_prompt(format!(
                "Action for {} selected device(s)",
                self.victims.len()
            ))
            .items(&options)
            .default(0)
            .interact_opt()
            .unwrap();

        selection.map(|idx| match idx {
            0 => Action::Reset,
            1 => Action::Delete,
            _ => Action::Cancel,
        })
    }

    fn recreate_devices(&self) {
        self.navigate_to_device_directory();
        for &index in &self.victims {
            println!(
                "  {} [{}]...",
                self.devices[index].name,
                self.parse_runtime(index)
            );
            Command::new("xcrun")
                .arg("simctl")
                .arg("create")
                .arg(&self.devices[index].name)
                .arg(&self.devices[index].device_type)
                .arg(&self.devices[index].runtime)
                .output()
                .expect("Failed to execute command");
        }
    }

    fn delete_device_data(&self) {
        for &index in &self.victims {
            println!(
                "  {} [{}]...",
                self.devices[index].name,
                self.parse_runtime(index)
            );
            Command::new("xcrun")
                .arg("simctl")
                .arg("delete")
                .arg(&self.devices[index].udid)
                .output()
                .expect("Failed to execute command");
        }
    }

    fn get_device_image_size(&self, udid: &str) -> String {
        if Path::new(udid).exists() {
            let output = Command::new("du")
                .arg("-sh")
                .arg(udid)
                .output()
                .expect("Failed to execute command");

            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr);
                return format!("Error: {}", err.trim());
            }

            String::from_utf8_lossy(&output.stdout)
                .split_whitespace()
                .next()
                .unwrap_or("Unknown")
                .to_string()
        } else {
            "Directory not found".to_string()
        }
    }

    fn list_devices(&self) {
        for (index, device) in self.devices.iter().enumerate() {
            let size = self.get_device_image_size(&device.udid);
            let runtime = self.parse_runtime(index);
            println!("{:<30} {:<10} {}", device.name, runtime, size);
        }
    }
}

fn main() {
    SimCleanerCLI::new();
}

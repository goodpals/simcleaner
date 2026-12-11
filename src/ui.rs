use crate::models::{Action, Device};
use crate::simctl;
use dialoguer::{MultiSelect, Select};
use owo_colors::OwoColorize;
use std::error::Error;
use std::path::Path;

pub fn select_devices(
    devices: &[Device],
    devices_dir: &Path,
) -> Result<Option<Vec<usize>>, Box<dyn Error>> {
    let choices: Vec<String> = devices
        .iter()
        .map(|device| {
            let size = simctl::get_device_size(devices_dir, &device.udid);
            format!(
                "{:<30} {:<15} {:<10} {}",
                device.name,
                device.short_runtime(),
                device.state,
                size
            )
        })
        .collect();

    let selection = MultiSelect::new()
        .with_prompt(
            "[↑↓] navigate, [space] un/select, [enter] submit, [q] quit"
                .blue()
                .to_string(),
        )
        .items(&choices)
        .report(false)
        .interact_opt()?;

    Ok(selection.filter(|sel| !sel.is_empty()))
}

pub fn print_selected_devices(devices: &[Device], selected: &[usize]) {
    println!("\nSelected {} device(s):", selected.len());
    for &index in selected {
        let device = &devices[index];
        println!(
            "  • {:<30} {:<15} {}",
            device.name,
            device.short_runtime(),
            device.state,
        );
    }
    println!();
}

pub fn prompt_action(count: usize) -> Result<Action, Box<dyn Error>> {
    let options = [
        "Reset to default (delete & recreate)",
        "Delete permanently",
        "Cancel",
    ];
    let selection = Select::new()
        .with_prompt(format!("Action for {count} selected device(s)"))
        .items(options)
        .default(0)
        .interact_opt()?;

    Ok(match selection {
        Some(0) => Action::Reset,
        Some(1) => Action::Delete,
        _ => Action::Cancel,
    })
}

pub fn print_devices(devices: &[Device], devices_dir: &Path) {
    for device in devices {
        let size = simctl::get_device_size(devices_dir, &device.udid);
        println!(
            "{:<30} {:<15} {}",
            device.name,
            device.short_runtime(),
            size
        );
    }
}

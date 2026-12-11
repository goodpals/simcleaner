use crate::models::{Action, Device, Mode, Runtime, format_bytes};
use crate::simctl;
use dialoguer::{Confirm, MultiSelect, Select};
use owo_colors::OwoColorize;
use std::error::Error;
use std::path::Path;

pub fn prompt_mode() -> Result<Option<Mode>, Box<dyn Error>> {
    let options = ["Devices", "Runtimes", "Cancel"];
    let selection = Select::new()
        .with_prompt("What would you like to clean?")
        .items(options)
        .default(0)
        .interact_opt()?;

    Ok(match selection {
        Some(0) => Some(Mode::Devices),
        Some(1) => Some(Mode::Runtimes),
        _ => None,
    })
}

pub fn select_devices(
    devices: &[Device],
    devices_dir: &Path,
) -> Result<Option<Vec<usize>>, Box<dyn Error>> {
    let choices: Vec<String> = devices
        .iter()
        .map(|device| {
            let size = simctl::get_device_size(devices_dir, &device.udid);
            format!(
                "{:<30} {:<15} {:<12} {}",
                device.name,
                device.short_runtime(),
                device.display_state(),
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
            device.display_state(),
        );
    }
    println!();
}

pub fn prompt_action(count: usize) -> Result<Action, Box<dyn Error>> {
    let options = [
        "Reset to default (erase)",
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

pub fn prompt_prune_unavailable(count: usize) -> Result<bool, Box<dyn Error>> {
    let confirmed = Confirm::new()
        .with_prompt(format!(
            "Found {count} unavailable device(s) from removed runtimes. Delete them now?"
        ))
        .default(true)
        .interact_opt()?;

    Ok(confirmed.unwrap_or(false))
}

pub fn prompt_shutdown_booted(count: usize) -> Result<bool, Box<dyn Error>> {
    let confirmed = Confirm::new()
        .with_prompt(format!(
            "{count} selected device(s) are Booted. Shut them down first?"
        ))
        .default(true)
        .interact_opt()?;

    Ok(confirmed.unwrap_or(false))
}

pub fn print_devices(devices: &[Device], devices_dir: &Path) {
    for device in devices {
        let size = simctl::get_device_size(devices_dir, &device.udid);
        println!(
            "{:<30} {:<15} {:<12} {}",
            device.name,
            device.short_runtime(),
            device.display_state(),
            size
        );
    }
}

pub fn select_runtimes(
    runtimes: &[Runtime],
    bundled_count: usize,
) -> Result<Option<Vec<usize>>, Box<dyn Error>> {
    if bundled_count > 0 {
        println!(
            "{}",
            format!("({bundled_count} bundled/non-deletable runtime(s) hidden)").dimmed()
        );
    }

    let choices: Vec<String> = runtimes
        .iter()
        .map(|rt| {
            format!(
                "{:<16} {:<10} {:<8} {:<8} last used: {}",
                rt.display_name(),
                rt.build,
                rt.state,
                format_bytes(rt.size_bytes),
                rt.last_used_date(),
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

pub fn print_selected_runtimes(runtimes: &[Runtime], selected: &[usize]) -> u64 {
    let mut total_bytes = 0;
    println!("\nSelected {} runtime(s):", selected.len());
    for &index in selected {
        let rt = &runtimes[index];
        total_bytes += rt.size_bytes;
        println!(
            "  • {:<16} {:<10} {}",
            rt.display_name(),
            rt.build,
            format_bytes(rt.size_bytes),
        );
    }
    println!("Total space to reclaim: {}\n", format_bytes(total_bytes));
    total_bytes
}

pub fn prompt_delete_runtimes(count: usize, total_bytes: u64) -> Result<bool, Box<dyn Error>> {
    let confirmed = Confirm::new()
        .with_prompt(format!(
            "Permanently delete {count} runtime(s) ({})?",
            format_bytes(total_bytes)
        ))
        .default(false)
        .interact_opt()?;

    Ok(confirmed.unwrap_or(false))
}

pub fn print_runtimes(runtimes: &[Runtime]) {
    if runtimes.is_empty() {
        println!("(none)");
        return;
    }

    for rt in runtimes {
        let tag = if rt.deletable { "" } else { " (bundled)" };
        println!(
            "{:<16} {:<10} {:<8} {}{}",
            rt.display_name(),
            rt.build,
            rt.state,
            format_bytes(rt.size_bytes),
            tag
        );
    }
}

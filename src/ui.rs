use crate::models::{Action, Device, Mode, Runtime, format_bytes};
use crate::simctl;
use dialoguer::{Confirm, MultiSelect, Select};
use owo_colors::OwoColorize;
use std::error::Error;
use std::path::Path;

// gigabyte in bytes
const GIB: u64 = 1024 * 1024 * 1024;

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
            format_device_row(device, &size)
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
            "  • {:<30} {} {}",
            device.name,
            format!("{:<15}", device.short_runtime()).cyan(),
            colour_device_state(device.display_state(), 12),
        );
    }
    println!();
}

pub fn prompt_action(count: usize) -> Result<Action, Box<dyn Error>> {
    let options = ["Reset to default (erase)", "Delete permanently", "Cancel"];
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
        println!("{}", format_device_row(device, &size));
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
        .map(|rt| format_runtime_row(rt, true))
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
            "  • {:<16} {} {}",
            rt.display_name(),
            format!("{:<10}", rt.build).dimmed(),
            colour_runtime_size(rt.size_bytes, 8),
        );
    }
    println!(
        "{} {}\n",
        "Total space to reclaim:".bold(),
        format_bytes(total_bytes).yellow().bold()
    );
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
        println!("{}", "(none)".dimmed());
        return;
    }

    for rt in runtimes {
        let tag = if rt.deletable {
            String::new()
        } else {
            format!(" {}", "(bundled)".dimmed())
        };
        println!("{}{}", format_runtime_row(rt, false), tag);
    }
}

fn format_device_row(device: &Device, size: &str) -> String {
    format!(
        "{:<30} {} {} {}",
        device.name,
        format!("{:<15}", device.short_runtime()).cyan(),
        colour_device_state(device.display_state(), 12),
        colour_size_str(size),
    )
}

fn format_runtime_row(rt: &Runtime, show_last_used: bool) -> String {
    let base = format!(
        "{:<16} {} {} {}",
        rt.display_name(),
        format!("{:<10}", rt.build).dimmed(),
        colour_runtime_state(&rt.state, 8),
        colour_runtime_size(rt.size_bytes, 8),
    );

    if show_last_used {
        let last_used = rt.last_used_date();
        let date = if last_used == "never" {
            last_used.dimmed().to_string()
        } else {
            last_used.to_string()
        };
        format!("{base} last used: {date}")
    } else {
        base
    }
}

fn colour_device_state(state: &str, width: usize) -> String {
    let padded = format!("{state:<width$}");
    match state {
        "Booted" => padded.green().to_string(),
        "Unavailable" => padded.red().to_string(),
        "Shutdown" => padded.dimmed().to_string(),
        _ => padded,
    }
}

fn colour_size_str(size: &str) -> String {
    if size.starts_with("Error:") {
        size.red().to_string()
    } else if size == "Directory not found" {
        size.dimmed().to_string()
    } else if size.ends_with('G') || size.ends_with('T') {
        size.yellow().to_string()
    } else {
        size.to_string()
    }
}

fn colour_runtime_state(state: &str, width: usize) -> String {
    let padded = format!("{state:<width$}");
    if state == "Ready" {
        padded.green().to_string()
    } else {
        padded.yellow().to_string()
    }
}

fn colour_runtime_size(bytes: u64, width: usize) -> String {
    let padded = format!("{:<width$}", format_bytes(bytes));
    if bytes >= 5 * GIB {
        padded.red().to_string()
    } else if bytes >= GIB {
        padded.yellow().to_string()
    } else {
        padded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_helpers_preserve_text() {
        assert!(colour_device_state("Booted", 12).contains("Booted"));
        assert!(colour_device_state("Unavailable", 12).contains("Unavailable"));
        assert!(colour_size_str("1.4G").contains("1.4G"));
        assert!(colour_runtime_size(8 * GIB, 8).contains("8.0G"));
    }
}

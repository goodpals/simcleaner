mod cli;
mod models;
mod simctl;
mod ui;

use clap::Parser;
use cli::Cli;
use models::{Action, Device, DeviceEntry, Mode, Runtime, format_bytes};
use owo_colors::OwoColorize;
use std::collections::HashSet;
use std::error::Error;
use std::process;

fn main() {
    if let Err(err) = run() {
        eprintln!("{} {}", "Error:".red(), err);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let mode = if cli.devices || cli.sort_by_size {
        Mode::Devices
    } else if cli.runtimes {
        Mode::Runtimes
    } else {
        let Some(mode) = ui::prompt_mode()? else {
            return Ok(());
        };
        mode
    };

    match mode {
        Mode::Devices => run_devices(cli.sort_by_size),
        Mode::Runtimes => run_runtimes(),
    }
}

fn run_devices(sort_by_size: bool) -> Result<(), Box<dyn Error>> {
    let devices_dir = simctl::devices_dir()?;
    let mut entries = simctl::list_device_entries(&devices_dir, sort_by_size)?;

    if prune_unavailable_entries(&entries)? {
        entries = simctl::list_device_entries(&devices_dir, sort_by_size)?;
    }

    if entries.is_empty() {
        println!("No simulator devices found.");
        return Ok(());
    }

    let Some(selected) = ui::select_devices(&entries)? else {
        return Ok(());
    };

    ui::print_selected_devices(&entries, &selected);

    let action = ui::prompt_action(selected.len())?;
    if action == Action::Cancel {
        println!("{}", "Cancelled.".dimmed());
        return Ok(());
    }

    let (ready, shutdown_ok) = prepare_booted_devices(&entries, &selected)?;
    if ready.is_empty() {
        println!("\nNo eligible devices to process.");
        return Ok(());
    }

    let before_total = total_device_bytes(&entries);
    let op_ok = match action {
        Action::Reset => {
            println!("\nErasing device data:");
            erase_selected(&entries, &ready)
        }
        Action::Delete => {
            println!("\nDeleting devices:");
            delete_selected_devices(&entries, &ready)
        }
        Action::Cancel => unreachable!(),
    };

    let updated = simctl::list_device_entries(&devices_dir, sort_by_size)?;
    let reclaimed = before_total.saturating_sub(total_device_bytes(&updated));
    let status = if shutdown_ok && op_ok {
        "Device data cleared.".green().to_string()
    } else {
        "Finished with errors.".yellow().to_string()
    };

    println!(
        "\n{status} ({}: {})\nNew devices state:\n",
        "reclaimed".bold(),
        format_bytes(reclaimed).yellow().bold()
    );

    ui::print_devices(&updated);
    Ok(())
}

fn run_runtimes() -> Result<(), Box<dyn Error>> {
    let runtimes = simctl::list_runtimes()?;
    let bundled_count = runtimes.iter().filter(|r| !r.deletable).count();
    let deletable: Vec<Runtime> = runtimes.into_iter().filter(|r| r.deletable).collect();

    if deletable.is_empty() {
        println!("No deletable simulator runtimes found.");
        if bundled_count > 0 {
            println!(
                "({bundled_count} bundled/non-deletable runtime(s) cannot be deleted via simctl)"
            );
        }
        return Ok(());
    }

    let Some(selected) = ui::select_runtimes(&deletable, bundled_count)? else {
        return Ok(());
    };

    let total_bytes = ui::print_selected_runtimes(&deletable, &selected);
    if !ui::prompt_delete_runtimes(selected.len(), total_bytes)? {
        println!("{}", "Cancelled.".dimmed());
        return Ok(());
    }

    println!("\nDeleting runtimes:");
    let (reclaimed, all_ok) = delete_selected_runtimes(&deletable, &selected);
    let status = if all_ok {
        "Runtimes deleted.".green().to_string()
    } else {
        "Finished with errors.".yellow().to_string()
    };

    println!(
        "\n{status} ({}: {})",
        "reclaimed".bold(),
        format_bytes(reclaimed).yellow().bold()
    );

    let devices = simctl::list_devices()?;
    prune_unavailable_devices(&devices)?;

    println!("\nRemaining runtimes:\n");
    let updated = simctl::list_runtimes()?;
    ui::print_runtimes(&updated);
    Ok(())
}

fn prune_unavailable_entries(entries: &[DeviceEntry]) -> Result<bool, Box<dyn Error>> {
    let count = entries.iter().filter(|e| !e.device.is_available).count();
    prune_unavailable_count(count)
}

fn prune_unavailable_devices(devices: &[Device]) -> Result<bool, Box<dyn Error>> {
    let count = devices.iter().filter(|d| !d.is_available).count();
    prune_unavailable_count(count)
}

fn prune_unavailable_count(unavailable_count: usize) -> Result<bool, Box<dyn Error>> {
    if unavailable_count > 0 && ui::prompt_prune_unavailable(unavailable_count)? {
        println!("\nPruning unavailable devices...");
        match simctl::delete_unavailable() {
            Ok(()) => {
                println!("{}\n", "Unavailable devices pruned.".green());
                return Ok(true);
            }
            Err(err) => eprintln!("  {} {}\n", "Error:".red(), err),
        }
    }
    Ok(false)
}

fn prepare_booted_devices(
    entries: &[DeviceEntry],
    selected: &[usize],
) -> Result<(Vec<usize>, bool), Box<dyn Error>> {
    let booted: Vec<usize> = selected
        .iter()
        .copied()
        .filter(|&i| entries[i].device.is_booted())
        .collect();

    if booted.is_empty() {
        return Ok((selected.to_vec(), true));
    }

    let mut skipped = HashSet::new();
    let mut all_ok = true;

    if ui::prompt_shutdown_booted(booted.len())? {
        println!("\nShutting down booted devices:");
        for index in booted {
            let device = &entries[index].device;
            println!("  {} [{}]...", device.name, device.short_runtime());
            if let Err(err) = simctl::shutdown_device(&device.udid) {
                eprintln!("    {} {}", "Error:".red(), err);
                skipped.insert(index);
                all_ok = false;
            }
        }
    } else {
        println!("\nSkipping booted device(s).");
        skipped.extend(booted);
    }

    let ready = selected
        .iter()
        .copied()
        .filter(|i| !skipped.contains(i))
        .collect();

    Ok((ready, all_ok))
}

fn erase_selected(entries: &[DeviceEntry], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let device = &entries[index].device;
        if !device.is_available {
            eprintln!(
                "  {} [{}]: {} unavailable device (delete it instead)",
                device.name,
                device.short_runtime(),
                "Skipped".yellow()
            );
            all_ok = false;
            continue;
        }

        println!("  {} [{}]...", device.name, device.short_runtime());
        if let Err(err) = simctl::erase_device(&device.udid) {
            eprintln!("    {} {}", "Error:".red(), err);
            all_ok = false;
        }
    }

    all_ok
}

fn delete_selected_devices(entries: &[DeviceEntry], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let device = &entries[index].device;
        println!("  {} [{}]...", device.name, device.short_runtime());
        if let Err(err) = simctl::delete_device(&device.udid) {
            eprintln!("    {} {}", "Error:".red(), err);
            all_ok = false;
        }
    }

    all_ok
}

fn total_device_bytes(entries: &[DeviceEntry]) -> u64 {
    entries.iter().filter_map(|e| e.size.bytes()).sum()
}

fn delete_selected_runtimes(runtimes: &[Runtime], targets: &[usize]) -> (u64, bool) {
    let mut reclaimed = 0;
    let mut all_ok = true;

    for &index in targets {
        let rt = &runtimes[index];
        println!("  {} ({})...", rt.display_name(), rt.build);
        match simctl::delete_runtime(&rt.identifier) {
            Ok(()) => reclaimed += rt.size_bytes,
            Err(err) => {
                eprintln!("    {} {}", "Error:".red(), err);
                all_ok = false;
            }
        }
    }

    (reclaimed, all_ok)
}

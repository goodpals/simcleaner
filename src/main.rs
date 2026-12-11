mod cli;
mod models;
mod simctl;
mod ui;

use clap::Parser;
use cli::Cli;
use models::{Action, Device, Mode, Runtime};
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

    let mode = if cli.devices {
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
        Mode::Devices => run_devices(),
        Mode::Runtimes => run_runtimes(),
    }
}

fn run_devices() -> Result<(), Box<dyn Error>> {
    let devices_dir = simctl::devices_dir()?;
    let mut devices = simctl::list_devices()?;

    prune_unavailable_if_needed(&mut devices)?;

    if devices.is_empty() {
        println!("No simulator devices found.");
        return Ok(());
    }

    let Some(selected) = ui::select_devices(&devices, &devices_dir)? else {
        return Ok(());
    };

    ui::print_selected_devices(&devices, &selected);

    let action = ui::prompt_action(selected.len())?;
    if action == Action::Cancel {
        println!("{}", "Cancelled.".dimmed());
        return Ok(());
    }

    let (ready, shutdown_ok) = prepare_booted_devices(&devices, &selected)?;
    if ready.is_empty() {
        println!("\nNo eligible devices to process.");
        return Ok(());
    }

    let op_ok = match action {
        Action::Reset => {
            println!("\nErasing device data:");
            erase_selected(&devices, &ready)
        }
        Action::Delete => {
            println!("\nDeleting devices:");
            delete_selected_devices(&devices, &ready)
        }
        Action::Cancel => unreachable!(),
    };

    if shutdown_ok && op_ok {
        println!("\n{}\nNew devices state:\n", "Device data cleared.".green());
    } else {
        println!(
            "\n{}\nNew devices state:\n",
            "Finished with errors.".yellow()
        );
    }

    let updated = simctl::list_devices()?;
    ui::print_devices(&updated, &devices_dir);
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
    let all_ok = delete_selected_runtimes(&deletable, &selected);

    if all_ok {
        println!("\n{}", "Runtimes deleted.".green());
    } else {
        println!("\n{}", "Finished with errors.".yellow());
    }

    let mut devices = simctl::list_devices()?;
    prune_unavailable_if_needed(&mut devices)?;

    println!("\nRemaining runtimes:\n");
    let updated = simctl::list_runtimes()?;
    ui::print_runtimes(&updated);
    Ok(())
}

fn prune_unavailable_if_needed(devices: &mut Vec<Device>) -> Result<(), Box<dyn Error>> {
    let unavailable_count = devices.iter().filter(|d| !d.is_available).count();
    if unavailable_count > 0 && ui::prompt_prune_unavailable(unavailable_count)? {
        println!("\nPruning unavailable devices...");
        match simctl::delete_unavailable() {
            Ok(()) => {
                println!("{}\n", "Unavailable devices pruned.".green());
                *devices = simctl::list_devices()?;
            }
            Err(err) => eprintln!("  {} {}\n", "Error:".red(), err),
        }
    }
    Ok(())
}

fn prepare_booted_devices(
    devices: &[Device],
    selected: &[usize],
) -> Result<(Vec<usize>, bool), Box<dyn Error>> {
    let booted: Vec<usize> = selected
        .iter()
        .copied()
        .filter(|&i| devices[i].is_booted())
        .collect();

    if booted.is_empty() {
        return Ok((selected.to_vec(), true));
    }

    let mut skipped = HashSet::new();
    let mut all_ok = true;

    if ui::prompt_shutdown_booted(booted.len())? {
        println!("\nShutting down booted devices:");
        for index in booted {
            let device = &devices[index];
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

fn erase_selected(devices: &[Device], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let device = &devices[index];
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

fn delete_selected_devices(devices: &[Device], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let device = &devices[index];
        println!("  {} [{}]...", device.name, device.short_runtime());
        if let Err(err) = simctl::delete_device(&device.udid) {
            eprintln!("    {} {}", "Error:".red(), err);
            all_ok = false;
        }
    }

    all_ok
}

fn delete_selected_runtimes(runtimes: &[Runtime], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let rt = &runtimes[index];
        println!("  {} ({})...", rt.display_name(), rt.build);
        if let Err(err) = simctl::delete_runtime(&rt.identifier) {
            eprintln!("    {} {}", "Error:".red(), err);
            all_ok = false;
        }
    }

    all_ok
}

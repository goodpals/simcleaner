mod cli;
mod models;
mod simctl;
mod ui;

use clap::Parser;
use cli::Cli;
use models::{Action, Device};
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
    let _cli = Cli::parse();
    let devices_dir = simctl::devices_dir()?;
    let mut devices = simctl::list_devices()?;

    let unavailable_count = devices.iter().filter(|d| !d.is_available).count();
    if unavailable_count > 0 && ui::prompt_prune_unavailable(unavailable_count)? {
        println!("\nPruning unavailable devices...");
        match simctl::delete_unavailable() {
            Ok(()) => {
                println!("Unavailable devices pruned.\n");
                devices = simctl::list_devices()?;
            }
            Err(err) => eprintln!("  {} {}\n", "Error:".red(), err),
        }
    }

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
        println!("Cancelled.");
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
            delete_selected(&devices, &ready)
        }
        Action::Cancel => unreachable!(),
    };

    if shutdown_ok && op_ok {
        println!("\nDevice data cleared.\nNew devices state:\n");
    } else {
        println!("\nFinished with errors.\nNew devices state:\n");
    }

    let updated = simctl::list_devices()?;
    ui::print_devices(&updated, &devices_dir);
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

fn delete_selected(devices: &[Device], targets: &[usize]) -> bool {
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

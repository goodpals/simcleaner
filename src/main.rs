mod models;
mod simctl;
mod ui;

use models::{Action, Device};
use owo_colors::OwoColorize;
use std::error::Error;
use std::process;

fn main() {
    if let Err(err) = run() {
        eprintln!("{} {}", "Error:".red(), err);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let devices_dir = simctl::devices_dir()?;
    let devices = simctl::list_devices()?;

    if devices.is_empty() {
        println!("No simulator devices found.");
        return Ok(());
    }

    let Some(selected) = ui::select_devices(&devices, &devices_dir)? else {
        return Ok(());
    };

    ui::print_selected_devices(&devices, &selected);

    let all_ok = match ui::prompt_action(selected.len())? {
        Action::Reset => {
            println!("\nDeleting device data:");
            let (deleted, delete_ok) = delete_selected(&devices, &selected);
            if deleted.is_empty() {
                println!("No devices were deleted; skipping recreate.");
                false
            } else {
                println!("Recreating following devices:");
                let recreate_ok = recreate_selected(&devices, &deleted);
                delete_ok && recreate_ok
            }
        }
        Action::Delete => {
            println!("\nDeleting device data:");
            let (_, delete_ok) = delete_selected(&devices, &selected);
            delete_ok
        }
        Action::Cancel => {
            println!("Cancelled.");
            return Ok(());
        }
    };

    if all_ok {
        println!("\nDevice data cleared.\nNew devices state:\n");
    } else {
        println!("\nFinished with errors.\nNew devices state:\n");
    }

    let updated = simctl::list_devices()?;
    ui::print_devices(&updated, &devices_dir);
    Ok(())
}

fn delete_selected(devices: &[Device], selected: &[usize]) -> (Vec<usize>, bool) {
    let mut deleted = Vec::new();
    let mut all_ok = true;

    for &index in selected {
        let device = &devices[index];
        println!("  {} [{}]...", device.name, device.short_runtime());
        match simctl::delete_device(&device.udid) {
            Ok(()) => deleted.push(index),
            Err(err) => {
                eprintln!("    {} {}", "Error:".red(), err);
                all_ok = false;
            }
        }
    }

    (deleted, all_ok)
}

fn recreate_selected(devices: &[Device], targets: &[usize]) -> bool {
    let mut all_ok = true;

    for &index in targets {
        let device = &devices[index];
        println!("  {} [{}]...", device.name, device.short_runtime());
        if let Err(err) = simctl::create_device(device) {
            eprintln!("    {} {}", "Error:".red(), err);
            all_ok = false;
        }
    }

    all_ok
}

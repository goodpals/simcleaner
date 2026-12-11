## 0.3.0
- Added simulator runtime cleanup (`simcleaner --runtimes`).
- Added `clap` CLI flags: `-d`/`--devices`, `-r`/`--runtimes`, `-s`/`--sort-by-size`, `--help`, and `--version`.
- Replaced delete-and-recreate reset with `xcrun simctl erase`, moved the action prompt before any destructive step, and added prompts to shut down `Booted` devices and prune `Unavailable` devices.
- Added colour-coded output plus selected total and net reclaimed disk space reporting.
- Fixed `du` size parsing (`du -sk` instead of broken `du | cut` pipe) and surfaced `simctl` errors instead of failing silently.
- Code refactors: more idiomatic Rust, and split into modules. Also added tests lol.

## 0.2.0
- UX improvements, better instructions, etc.

## 0.1.0
- Initial release.

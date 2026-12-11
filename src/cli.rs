use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Clean up or reset iOS Simulator devices and runtimes"
)]
pub struct Cli {
    /// Manage simulator devices
    #[arg(short, long, conflicts_with = "runtimes")]
    pub devices: bool,

    /// Manage simulator runtimes
    #[arg(short, long, conflicts_with = "devices")]
    pub runtimes: bool,

    /// Sort simulator devices by disk usage (largest first)
    #[arg(short, long, conflicts_with = "runtimes")]
    pub sort_by_size: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_devices_flag() {
        let cli = Cli::try_parse_from(["simcleaner", "-d"]).unwrap();
        assert!(cli.devices);
        assert!(!cli.runtimes);
        assert!(!cli.sort_by_size);
    }

    #[test]
    fn parses_runtimes_flag() {
        let cli = Cli::try_parse_from(["simcleaner", "--runtimes"]).unwrap();
        assert!(cli.runtimes);
        assert!(!cli.devices);
        assert!(!cli.sort_by_size);
    }

    #[test]
    fn parses_sort_by_size_flag() {
        let cli = Cli::try_parse_from(["simcleaner", "-s"]).unwrap();
        assert!(cli.sort_by_size);
        assert!(!cli.runtimes);
    }

    #[test]
    fn rejects_conflicting_flags() {
        assert!(Cli::try_parse_from(["simcleaner", "-d", "-r"]).is_err());
        assert!(Cli::try_parse_from(["simcleaner", "-s", "-r"]).is_err());
    }
}

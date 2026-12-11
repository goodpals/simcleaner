use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Clean up or reset iOS Simulator devices and runtimes"
)]
pub struct Cli {}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }
}

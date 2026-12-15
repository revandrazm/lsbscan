use std::process::ExitCode;

use clap::Parser;
use lsbscan::ScanConfig;
use lsbscan::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = match ScanConfig::new(cli.threshold, cli.step) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(2);
        }
    };

    println!(
        "{} -t {} -s {}",
        cli.image.display(),
        config.threshold(),
        config.step()
    );
}

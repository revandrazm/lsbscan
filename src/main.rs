use std::process::ExitCode;

use clap::Parser;
use lsbscan::cli::Cli;
use lsbscan::report::report;
use lsbscan::{ScanConfig, scan};

fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = match ScanConfig::new(cli.threshold, cli.step) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(2);
        }
    };

    let scan_report = match scan(&cli.image_path, &config) {
        Ok(scan_report) => scan_report,
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(2);
        }
    };

    let final_report = report(&cli.image_path, &config, &scan_report);
    print!("{}", final_report);

    if scan_report.embedded() {
        return ExitCode::from(1);
    } else if !scan_report.analyzed() {
        return ExitCode::from(2);
    }

    ExitCode::SUCCESS
}

use std::process::ExitCode;

use clap::Parser;
use lsbscan::ScanConfig;
use lsbscan::cli::Cli;
use lsbscan::image_io::ImageData;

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
        cli.image_path.display(),
        config.threshold(),
        config.step()
    );

    let image = match ImageData::load(&cli.image_path) {
        Ok(image) => image,
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(2);
        }
    };

    println!("w: {} h: {}", image.width(), image.height());

    ExitCode::SUCCESS
}

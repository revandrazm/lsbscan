use std::path::PathBuf;

use clap::{Parser, value_parser};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[arg()]
    pub image_path: PathBuf,

    #[arg(short, long, default_value_t = 0.95)]
    pub threshold: f64,

    #[arg(short, long, default_value_t=5, value_parser=value_parser!(u8).range(1..=100))]
    pub step: u8,
}

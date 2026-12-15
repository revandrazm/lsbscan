use std::fmt;

pub mod analysis;
pub mod cli;
pub mod histogram;
pub mod image_io;
pub mod report;

#[derive(Debug)]
pub enum ScanError {
    Io(std::io::Error),
    Decode(image::ImageError),
    InvalidConfig(String),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanError::Io(e) => write!(f, "cannot read file: {e}"),
            ScanError::Decode(e) => write!(f, "not a valid PNG: {e}"),
            ScanError::InvalidConfig(msg) => write!(f, "invalid config: {msg}"),
        }
    }
}

impl std::error::Error for ScanError {}

pub struct ScanConfig {
    threshold: f64,
    step: u8,
}

impl ScanConfig {
    pub fn new(threshold: f64, step: u8) -> Result<Self, ScanError> {
        if !(0.0..=1.0).contains(&threshold) {
            return Err(ScanError::InvalidConfig(
                "threshold value must be between 0.0 and 1.0".to_string(),
            ));
        }

        if !(1..=100).contains(&step) {
            return Err(ScanError::InvalidConfig(
                "step value must be between 1 and 100".to_string(),
            ));
        }

        Ok(ScanConfig { threshold, step })
    }

    pub fn threshold(&self) -> f64 {
        self.threshold
    }

    pub fn step(&self) -> u8 {
        self.step
    }
}

use crate::{
    analysis::chi_square::ChannelReport,
    image_io::{Channel, ImageData},
};
use std::{fmt, path::Path};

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

pub struct ScanReport {
    width: u32,
    height: u32,
    reports: [ChannelReport; 3],
}

impl ScanConfig {
    pub fn new(threshold: f64, step: u8) -> Result<ScanConfig, ScanError> {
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

impl ScanReport {
    pub fn embedded(&self) -> bool {
        self.reports.iter().any(|report| report.flagged())
    }

    pub fn analyzed(&self) -> bool {
        self.reports.iter().any(|report| report.analyzed())
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn reports(&self) -> &[ChannelReport] {
        &self.reports
    }
}

pub fn scan(path: &Path, config: &ScanConfig) -> Result<ScanReport, ScanError> {
    let image = ImageData::load(path)?;

    let reports = [
        ChannelReport::scan(Channel::Red, image.channel(Channel::Red), config),
        ChannelReport::scan(Channel::Green, image.channel(Channel::Green), config),
        ChannelReport::scan(Channel::Blue, image.channel(Channel::Blue), config),
    ];

    Ok(ScanReport {
        width: image.width(),
        height: image.height(),
        reports,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_values() {
        assert!(ScanConfig::new(0.95, 5).is_ok());
    }

    #[test]
    fn accepts_edge_values() {
        assert!(ScanConfig::new(0.0, 1).is_ok());
        assert!(ScanConfig::new(1.0, 100).is_ok());
    }

    #[test]
    fn rejects_threshold_out_of_range() {
        assert!(ScanConfig::new(-0.1, 5).is_err());
        assert!(ScanConfig::new(1.1, 5).is_err());
    }

    #[test]
    fn rejects_nan_threshold() {
        assert!(ScanConfig::new(f64::NAN, 5).is_err());
    }

    #[test]
    fn rejects_step_out_of_range() {
        assert!(ScanConfig::new(0.95, 0).is_err());
        assert!(ScanConfig::new(0.95, 101).is_err());
    }

    #[test]
    fn getters_return_given_values() {
        let config = ScanConfig::new(0.8, 10).unwrap();
        assert_eq!(config.threshold(), 0.8);
        assert_eq!(config.step(), 10);
    }
}

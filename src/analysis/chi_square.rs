use crate::{ScanConfig, histogram::Histogram, image_io::Channel};
use statrs::distribution::{ChiSquared, ContinuousCDF};
use std::cmp::min;

pub struct ChiSquareResult {
    chi_squared: f64,
    degree_of_freedom: u64,
    p_value: f64,
    pairs_used: u64,
}

pub struct WindowResult {
    percent: u8,
    pixel_count: usize,
    chi_square: Option<ChiSquareResult>,
}

pub struct ChannelReport {
    channel: Channel,
    windows: Vec<WindowResult>,
    estimated_percent: Option<u8>,
}

impl ChiSquareResult {
    pub fn from_histogram(histogram: &Histogram) -> Option<ChiSquareResult> {
        let mut chi_squared = 0.0;
        let mut pairs_used = 0;

        for k in 0..128 {
            let pair = histogram.pair(k);
            let even = pair.0 as f64;
            let odd = pair.1 as f64;
            let expected = (even + odd) / 2.0;

            if expected < 5.0 {
                continue;
            }

            chi_squared += (even - expected) * (even - expected) / expected;
            pairs_used += 1;
        }

        if pairs_used < 2 {
            return None;
        }

        let degree_of_freedom = pairs_used - 1;

        let p_value = ChiSquared::new(degree_of_freedom as f64)
            .ok()?
            .sf(chi_squared);

        Some(ChiSquareResult {
            chi_squared,
            degree_of_freedom,
            p_value,
            pairs_used,
        })
    }

    pub fn chi_squared(&self) -> f64 {
        self.chi_squared
    }

    pub fn degree_of_freedom(&self) -> u64 {
        self.degree_of_freedom
    }

    pub fn p_value(&self) -> f64 {
        self.p_value
    }

    pub fn pairs_used(&self) -> u64 {
        self.pairs_used
    }
}

impl WindowResult {
    pub fn percent(&self) -> u8 {
        self.percent
    }

    pub fn pixel_count(&self) -> usize {
        self.pixel_count
    }

    pub fn chi_square(&self) -> Option<&ChiSquareResult> {
        self.chi_square.as_ref()
    }
}

impl ChannelReport {
    pub fn scan(channel: Channel, values: &[u8], config: &ScanConfig) -> ChannelReport {
        let mut estimated_percent = None;

        let mut histogram = Histogram::new();
        let mut windows: Vec<WindowResult> = vec![];

        let step = config.step();
        let mut previous = 0;
        let mut run_ended = false;

        for i in 1..=100_u8.div_ceil(step) {
            let percent = min(i * step, 100);

            let pixel_count = values.len() * percent as usize / 100;
            histogram.add(&values[previous..pixel_count]);

            previous = pixel_count;
            let chi_square = ChiSquareResult::from_histogram(&histogram);

            if let Some(result) = &chi_square {
                if result.p_value() >= config.threshold() && !run_ended {
                    estimated_percent = Some(percent)
                } else {
                    run_ended = true;
                }
            }

            let window = WindowResult {
                percent,
                pixel_count,
                chi_square,
            };

            windows.push(window);
        }

        ChannelReport {
            channel,
            windows,
            estimated_percent,
        }
    }

    pub fn analyzed(&self) -> bool {
        self.windows
            .iter()
            .any(|window| window.chi_square.is_some())
    }

    pub fn channel(&self) -> Channel {
        self.channel
    }

    pub fn windows(&self) -> &[WindowResult] {
        &self.windows
    }

    pub fn estimated_percent(&self) -> Option<u8> {
        self.estimated_percent
    }

    pub fn flagged(&self) -> bool {
        self.estimated_percent.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn histogram_from(counts: &[(u8, usize)]) -> Histogram {
        let mut values = Vec::new();

        for &(value, count) in counts {
            values.extend(std::iter::repeat_n(value, count));
        }

        let mut histogram = Histogram::new();
        histogram.add(&values);

        histogram
    }

    #[test]
    fn clean_histogram_gives_low_p() {
        let histogram = histogram_from(&[
            (200, 1000),
            (201, 600),
            (202, 300),
            (203, 700),
            (204, 900),
            (205, 500),
            (206, 400),
            (207, 800),
        ]);
        let result = ChiSquareResult::from_histogram(&histogram).unwrap();

        assert!((result.chi_squared() - 254.0).abs() < 0.5);
        assert_eq!(result.degree_of_freedom(), 3);
        assert_eq!(result.pairs_used(), 4);
        assert!(result.p_value() < 0.01);
    }

    #[test]
    fn stego_histogram_gives_high_p() {
        let histogram = histogram_from(&[
            (200, 805),
            (201, 795),
            (202, 495),
            (203, 505),
            (204, 706),
            (205, 694),
            (206, 596),
            (207, 604),
        ]);
        let result = ChiSquareResult::from_histogram(&histogram).unwrap();

        assert!((result.chi_squared() - 0.16).abs() < 0.05);
        assert!((result.p_value() - 0.98).abs() < 0.01)
    }

    #[test]
    fn one_usable_pair_is_insufficient() {
        let histogram = histogram_from(&[(10, 20), (11, 20)]);
        let result = ChiSquareResult::from_histogram(&histogram);

        assert!(result.is_none());
    }

    #[test]
    fn half_balanced_channel_is_flagged_near_50() {
        let mut values: Vec<u8> = (0..20_000).map(|i| (i % 256) as u8).collect();
        values.extend((0..20_000).map(|i| ((i % 128) * 2) as u8));

        let config = ScanConfig::new(0.95, 5).unwrap();
        let report = ChannelReport::scan(Channel::Red, &values, &config);

        assert!(report.flagged());
        let estimate = report.estimated_percent().unwrap();
        assert!((50..=60).contains(&estimate));
    }
}

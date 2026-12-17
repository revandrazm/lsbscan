use crate::histogram::Histogram;
use statrs::distribution::{ChiSquared, ContinuousCDF};

pub struct ChiSquareResult {
    chi_squared: f64,
    degree_of_freedom: u64,
    p_value: f64,
    pairs_used: u64,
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

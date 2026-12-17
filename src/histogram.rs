pub struct Histogram {
    counters: [u64; 256],
    running_total: u64,
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

impl Histogram {
    pub fn new() -> Histogram {
        Histogram {
            counters: [0; 256],
            running_total: 0,
        }
    }

    pub fn add(&mut self, channel: &[u8]) {
        for value in channel.iter() {
            self.counters[*value as usize] += 1;

            self.running_total += 1;
        }
    }

    pub fn count(&self, value: u8) -> u64 {
        self.counters[value as usize]
    }

    pub fn pair(&self, k: u8) -> (u64, u64) {
        (self.count(2 * k), self.count(2 * k + 1))
    }

    pub fn total(&self) -> u64 {
        self.running_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_total_match_input() {
        let channel = [0, 1, 1, 2, 255, 255, 255];
        let mut histogram = Histogram::new();
        histogram.add(&channel);

        assert_eq!(histogram.count(0), 1);
        assert_eq!(histogram.count(1), 2);
        assert_eq!(histogram.count(2), 1);
        assert_eq!(histogram.count(255), 3);

        assert_eq!(histogram.total(), 7);
    }

    #[test]
    fn pair_returns_even_and_odd_counts() {
        let channel = [0, 1, 1, 2, 255, 255, 255];
        let mut histogram = Histogram::new();
        histogram.add(&channel);

        assert_eq!(histogram.pair(0), (1, 2));
        assert_eq!(histogram.pair(1), (1, 0));
        assert_eq!(histogram.pair(127), (0, 3));
    }
}

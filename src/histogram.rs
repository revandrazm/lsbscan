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

    pub fn count_channel_value(&mut self, channel: &[u8]) {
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

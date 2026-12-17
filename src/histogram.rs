pub struct Histogram {
    counters: [u64; 256],
    running_total: u64,
}

impl Histogram {
    pub fn count_channel_value(&mut self, channel: Vec<u8>) {
        for value in channel.iter() {
            self.counters[*value as usize] += 1;
            self.running_total += 1;
        }
    }
}

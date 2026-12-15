#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Channel {
    Red,
    Green,
    Blue,
}

pub struct ImageData {
    width: u32,
    height: u32,
    channels: [Vec<u8>; 3],
}

impl ImageData {
    fn split(width: u32, height: u32, raw_bytes: &[u8]) -> ImageData {
        assert_eq!(raw_bytes.len(), width as usize * height as usize * 3);

        let image_size = width as usize * height as usize;
        let mut channels: [Vec<u8>; 3] = [
            Vec::with_capacity(image_size),
            Vec::with_capacity(image_size),
            Vec::with_capacity(image_size),
        ];

        for pixel in raw_bytes.chunks_exact(3) {
            channels[0].push(pixel[0]);
            channels[1].push(pixel[1]);
            channels[2].push(pixel[2]);
        }

        ImageData {
            width,
            height,
            channels,
        }
    }

    pub fn channel(&self, channel: Channel) -> &[u8] {
        &self.channels[channel as usize]
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_2x2_sorts_bytes_into_channels() {
        let raw = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let data = ImageData::split(2, 2, &raw);

        assert_eq!(data.width(), 2);
        assert_eq!(data.height(), 2);
        assert_eq!(data.channels[Channel::Red as usize], vec![1, 4, 7, 10]);
        assert_eq!(data.channels[Channel::Green as usize], vec![2, 5, 8, 11]);
        assert_eq!(data.channels[Channel::Blue as usize], vec![3, 6, 9, 12]);
    }
}

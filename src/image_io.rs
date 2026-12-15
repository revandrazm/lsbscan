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

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

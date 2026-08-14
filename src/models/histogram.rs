#[derive(Clone, Debug)]
pub struct Histogram {
    pub width: u32,
    pub height: u32,
    pub freq: Vec<u64>,
    pub color: Vec<image::Rgb<u64>>,
}

impl Histogram {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height) as usize;

        Self {
            width,
            height,
            freq: vec![0; size],
            color: vec![image::Rgb([0, 0, 0]); size],
        }
    }

    #[inline]
    pub fn index(&self, x: u32, y: u32) -> usize {
        (y * self.width + x) as usize
    }
}

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Histogram {
    pub freq: HashMap<(u32, u32), u64>,
    pub color: HashMap<(u32, u32), image::Rgb<u64>>,
}

impl Histogram {
    pub fn new() -> Self {
        Self {
            freq: HashMap::new(),
            color: HashMap::new(),
        }
    }
}

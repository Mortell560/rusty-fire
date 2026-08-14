use image::ImageBuffer;
use image::Pixel;
use rand::RngExt;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

use crate::models::Function;
use crate::models::Histogram;
use crate::models::Point;

pub fn generate_flame(
    max_x: u32,
    max_y: u32,
    output_path: String,
    max_iter: u64,
    num_functions: u32,
) {
    let mut img: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> =
        image::ImageBuffer::new(max_x, max_y);
    let mut hist = Histogram::new();
    let mut rng = rand::rng();

    // Gen functions
    let mut functions = Vec::new();
    let weights: Vec<f64> = (0..num_functions)
        .map(|_| rng.random_range(0.0..1.0))
        .collect();
    let dist = WeightedIndex::new(&weights).unwrap();

    for _ in 0..num_functions {
        functions.push(Function::new());
    }

    // Fill histograms
    println!("Filling histograms...");
    for _ in 0..max_iter {
        let rand_x = rand::random_range(0..max_x);
        let rand_y = rand::random_range(0..max_y);
        let p = Point(rand_x as f64, rand_y as f64);

        let f = &functions[dist.sample(&mut rng)];
        let temp_p = f.apply(&p);
        let new_p = Point((temp_p.0 + 1.0) * 0.5 * max_x as f64, (1.0 - temp_p.1) * 0.5 * max_y as f64); // offset for the image later on

        hist.freq
            .entry((new_p.0 as u32, new_p.1 as u32))
            .and_modify(|e| {
                *e += 1;
            })
            .or_insert(1);

        let color = hist
            .color
            .entry((new_p.0 as u32, new_p.1 as u32))
            .or_insert(image::Rgb([0, 0, 0]));

        for i in 0..3 {
            color.0[i] += f.color.0[i] as u64;
            color.0[i] /= 2;
        }
    }

    println!("Rendering...");
    // Render properly
    for key in hist.color.keys() {
        let color = hist.color[&key];
        let freq = hist.freq[&key];

        let rgb = image::Rgb([
            (color.0[0] / freq as u64) as u8,
            (color.0[1] / freq as u64) as u8,
            (color.0[2] / freq as u64) as u8,
        ]);

        if (key.0 < max_x) && (key.1 < max_y) {
            let pixel = img.get_pixel_mut(key.0, key.1);
            *pixel = rgb;
        }
        
    }

    println!("Saving...");
    img.save(output_path).unwrap();
}

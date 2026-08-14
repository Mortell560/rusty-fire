use rand::RngExt;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

use crate::models::Function;
use crate::models::Histogram;
use crate::models::Point;

///
/// A simple function that follows Scott Draves algorithm: [wikipedia](https://en.wikipedia.org/wiki/Fractal_flame) & [paper](https://flam3.com/flame_draves.pdf)
///
/// **max_x**: width of the image
///
/// **max_y**: heigh of the image
///
/// **output_path**: String path where to output the PNG file
///
/// **max_iter**: Number of iteration for the algorithm
///
/// **num_functions**: Number of functions generated (not variations)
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

    let mut p = Point(
        rand::random_range(-1.0..1.0) as f64,
        rand::random_range(-1.0..1.0) as f64,
        image::Rgb([0, 0, 0]),
    );

    for _ in 0..max_iter {
        let f = &functions[dist.sample(&mut rng)];

        p = f.apply(&p);

        for i in 0..3 {
            p.2.0[i] = ((p.2.0[i] as u16 + f.color.0[i] as u16) / 2) as u8;
        }

        let new_p = Point(
            (p.0 + 1.0) * 0.5 * max_x as f64,
            (1.0 - p.1) * 0.5 * max_y as f64,
            p.2,
        ); // offset for the image later on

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
            color.0[i] += p.2.0[i] as u64;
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

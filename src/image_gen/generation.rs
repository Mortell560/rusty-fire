use crate::models::Function;
use crate::models::Histogram;
use crate::models::Point;

use rand::RngExt;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;
use rand::rngs::SmallRng;
use rayon::prelude::*;

pub fn generate_flame(
    max_x: u32,
    max_y: u32,
    output_path: String,
    max_iter: u64,
    num_functions: u32,
    gamma: f64,
    supersample: u32,
) {
    let mut rng = rand::rng();

    // ------------------------------------------------------------
    // Generate flame functions and their selection weights.
    // ------------------------------------------------------------

    let weights: Vec<f64> = (0..num_functions)
        .map(|_| rng.random_range(0.0..1.0))
        .collect();

    let dist = WeightedIndex::new(&weights).unwrap();

    let functions: Vec<Function> = (0..num_functions).map(|_| Function::new()).collect();

    // ------------------------------------------------------------
    // Supersampled histogram dimensions.
    //
    // Example:
    //
    // output      = 1000 x 1000
    // supersample = 3
    // histogram   = 3000 x 3000
    // ------------------------------------------------------------

    let hist_width = max_x * supersample;
    let hist_height = max_y * supersample;

    println!(
        "Filling histogram ({}x{} -> {}x{})...",
        hist_width, hist_height, max_x, max_y
    );

    // ------------------------------------------------------------
    // Generate the histogram in parallel.
    // ------------------------------------------------------------

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(14)
        .build()
        .unwrap();

    let hist = pool.install(|| {
        (0..max_iter)
            .into_par_iter()
            .fold(
                || {
                    let mut rng = rand::make_rng::<SmallRng>();

                    // Every Rayon worker gets its own initial point.
                    //
                    // The point lives in mathematical coordinates,
                    // not image/pixel coordinates.
                    let p = Point(rng.random_range(-1.0..1.0), rng.random_range(-1.0..1.0));

                    (Histogram::new(hist_width, hist_height), rng, p)
                },
                |(mut hist, mut rng, mut p), _| {
                    // ------------------------------------------------
                    // Choose a function according to its weight.
                    // ------------------------------------------------

                    let function_index = dist.sample(&mut rng);
                    let f = &functions[function_index];

                    // ------------------------------------------------
                    // Apply the flame transformation.
                    //
                    // IMPORTANT:
                    //
                    // The output becomes the input for the next
                    // iteration.
                    // ------------------------------------------------

                    p = f.apply(&p);

                    // ------------------------------------------------
                    // Map mathematical coordinates [-1, 1] to the
                    // supersampled histogram.
                    // ------------------------------------------------

                    let x = ((p.0 + 1.0) * 0.5 * hist_width as f64) as u32;

                    let y = ((1.0 - p.1) * 0.5 * hist_height as f64) as u32;

                    // ------------------------------------------------
                    // Ignore points outside the histogram.
                    // ------------------------------------------------

                    if x < hist_width && y < hist_height {
                        let index = hist.index(x, y);

                        // Increment hit count.
                        hist.freq[index] += 1;

                        // Accumulate the color of the selected
                        // function.
                        for channel in 0..3 {
                            hist.color[index].0[channel] += f.color.0[channel] as u64;
                        }
                    }

                    (hist, rng, p)
                },
            )
            .map(|(hist, _, _)| hist)
            .reduce(
                || Histogram::new(hist_width, hist_height),
                |mut a, b| {
                    // ------------------------------------------------
                    // Merge worker histograms.
                    // ------------------------------------------------

                    for i in 0..a.freq.len() {
                        a.freq[i] += b.freq[i];

                        for channel in 0..3 {
                            a.color[i].0[channel] += b.color[i].0[channel];
                        }
                    }

                    a
                },
            )
    });
    // ------------------------------------------------------------
    // Render
    // ------------------------------------------------------------

    println!("Rendering...");

    let mut img: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> =
        image::ImageBuffer::new(max_x, max_y);

    // Maximum number of hits in any single histogram cell.
    let frequency_max = hist.freq.iter().copied().max().unwrap_or(0) as f64;

    if frequency_max > 0.0 {
        let cell_count = (supersample * supersample) as f64;

        for y in 0..max_y {
            for x in 0..max_x {
                let hist_x_start = x * supersample;
                let hist_y_start = y * supersample;

                let mut frequency_sum = 0u64;

                // Sum of all color values across all samples.
                //
                // Unlike the previous implementation, we weight each
                // histogram cell by its number of hits.
                let mut color_sum = [0.0f64; 3];

                for hy in hist_y_start..hist_y_start + supersample {
                    for hx in hist_x_start..hist_x_start + supersample {
                        let index = hist.index(hx, hy);

                        let freq = hist.freq[index];

                        if freq == 0 {
                            continue;
                        }

                        frequency_sum += freq;

                        // hist.color contains the accumulated color
                        // for every hit in this histogram cell.
                        //
                        // Add it directly rather than dividing by freq.
                        for channel in 0..3 {
                            color_sum[channel] += hist.color[index].0[channel] as f64;
                        }
                    }
                }

                // No samples -> black.
                if frequency_sum == 0 {
                    continue;
                }

                // ----------------------------------------------------
                // Frequency average
                // ----------------------------------------------------
                //
                // Empty histogram cells still count here.
                //
                // For a 3x3 supersampled pixel:
                //
                // frequency_avg = total hits / 9
                //
                let frequency_avg = frequency_sum as f64 / cell_count;

                // ----------------------------------------------------
                // Frequency-weighted color average
                // ----------------------------------------------------
                //
                // Every recorded sample contributes its color.
                //
                // This means that if one histogram cell has:
                //
                //   1000 red samples
                //
                // and another has:
                //
                //   1 blue sample
                //
                // the resulting color will be overwhelmingly red.
                //
                let color_avg = [
                    color_sum[0] / frequency_sum as f64,
                    color_sum[1] / frequency_sum as f64,
                    color_sum[2] / frequency_sum as f64,
                ];

                // ----------------------------------------------------
                // Logarithmic density
                // ----------------------------------------------------
                //
                // Convert histogram density into an alpha/brightness
                // value.
                //
                // Higher frequency -> brighter.
                // Lower frequency  -> darker.
                //
                let alpha = (frequency_avg.ln() / frequency_max.ln()).clamp(0.0, 1.0);

                // ----------------------------------------------------
                // Gamma correction
                // ----------------------------------------------------

                let brightness = alpha.powf(1.0 / gamma);

                // ----------------------------------------------------
                // Apply brightness to the color.
                // ----------------------------------------------------

                let rgb = image::Rgb([
                    (color_avg[0] * brightness).clamp(0.0, 255.0) as u8,
                    (color_avg[1] * brightness).clamp(0.0, 255.0) as u8,
                    (color_avg[2] * brightness).clamp(0.0, 255.0) as u8,
                ]);

                *img.get_pixel_mut(x, y) = rgb;
            }
        }
    }

    // ------------------------------------------------------------
    // Save
    // ------------------------------------------------------------

    println!("Saving...");
    img.save(output_path).unwrap();
}

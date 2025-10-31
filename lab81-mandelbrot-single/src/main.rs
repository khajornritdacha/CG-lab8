use image::{ImageBuffer, Rgb};
use std::time::Instant;
use num_complex::Complex;
use hsv_to_rgb::hsv_to_rgb;

fn main() {
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 100;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    let x_min: f64 = -2.0;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    let start = Instant::now();
    for y in 0..image_height {
        for x in 0..image_width {
            // Map pixel to complex plane
            let cx = x_min + (x as f64 / image_width as f64) * (x_max - x_min);
            let cy = y_min + (y as f64 / image_height as f64) * (y_max - y_min);
            let c = Complex::new(cx, cy);

            // Calculate Mandelbrot iterations
            let mut z = Complex::new(0.0, 0.0);
            let mut iterations = 0;
            while iterations < max_iterations && z.norm() <= 2.0 {
                z = z * z + c;
                iterations += 1;
            }

            // Map iterations to color
            let hue = (iterations as f32 / max_iterations as f32) * 360.0; // Cast to f32
            let rgb = hsv_to_rgb(hue, 1.0, if iterations < max_iterations { 1.0 } else { 0.0 });
            let pixel: Rgb<u8> = rgb;

            imgbuf.put_pixel(x, y, pixel);
        }
    }

    let duration = start.elapsed();
    println!("Rendering time: {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_single.png").unwrap();
    println!("Image saved to ./out/mandelbrot_single.png");
}
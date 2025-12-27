use std::path::PathBuf;
use std::process;

use clap::Parser;
use image::{GenericImageView, ImageFormat, ImageReader, Rgb, RgbImage};

#[derive(Parser)]
struct Cli {
    /// The image file to turn into pixel art.
    file: PathBuf,
    /// The height, in pixels, of the output image.
    #[arg(long)]
    height: Option<u32>,
    /// The width, in pixels, of the output image.
    #[arg(long)]
    width: Option<u32>,
}

fn main() {
    let cli = Cli::parse();
    let image =
        ImageReader::open(&cli.file).expect("failed to open image file").decode().expect("failed to decode image file");

    let (height, width) = match (cli.height, cli.width) {
        (Some(height), Some(width)) => (height, width),
        (None, None) => (256, 256),
        (Some(_), None) => {
            eprintln!("--width must be provided with --height");
            process::exit(1);
        }
        (None, Some(_)) => {
            eprintln!("--height must be provided with --width");
            process::exit(1);
        }
    };

    if height >= image.height() || width >= image.width() {
        eprintln!(
            "input image ({}x{}) must be larger than the output image ({}x{})",
            image.width(),
            image.height(),
            width,
            height
        );
        process::exit(1);
    }

    // TODO: Image dimensions should be able to not be evenly divisible, but they
    // can't for now.
    if image.height() % height != 0 || image.width() % width != 0 {
        eprintln!(
            "dimensions of input image ({}x{}) must evenly divide those of the output image ({}x{})",
            image.width(),
            image.height(),
            width,
            height
        );
        process::exit(1);
    }

    let mut output_image = RgbImage::new(width, height);
    let height_scale = image.height() / height;
    let width_scale = image.width() / width;
    let mut samples = Vec::with_capacity((height_scale * width_scale) as usize);

    for y in 0..height {
        for x in 0..width {
            for inner_y in 0..height_scale {
                for inner_x in 0..width_scale {
                    samples.push(image.get_pixel(x * width_scale + inner_x, y * height_scale + inner_y));
                }
            }

            let mut r_sum: u32 = 0;
            let mut g_sum: u32 = 0;
            let mut b_sum: u32 = 0;

            for sample in &samples {
                r_sum += sample[0] as u32;
                g_sum += sample[1] as u32;
                b_sum += sample[2] as u32;
            }

            let r = (r_sum / samples.len() as u32) as u8;
            let g = (g_sum / samples.len() as u32) as u8;
            let b = (b_sum / samples.len() as u32) as u8;

            let color = Rgb([r, g, b]);
            output_image.put_pixel(x, y, color);

            samples.clear();
        }
    }

    output_image.save_with_format("output.jpg", ImageFormat::Jpeg).expect("failed to save output image");
}

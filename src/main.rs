use std::num::NonZero;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use image::{GenericImageView, ImageFormat, ImageReader, Rgb, RgbImage};
use kentro::KMeans;
use ndarray::Array2;

const DEFAULT_SIZE: u32 = 64;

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

    /// The number of distinct colors to use in the output image.
    #[arg(long)]
    num_colors: Option<NonZero<usize>>,

    /// The file path to output to.
    #[arg(long, short)]
    output: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let image =
        ImageReader::open(&cli.file).expect("failed to open image file").decode().expect("failed to decode image file");

    let (height, width) = match (cli.height, cli.width) {
        (Some(height), Some(width)) => (height, width),
        (None, None) => (DEFAULT_SIZE, DEFAULT_SIZE),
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

    let data: Vec<_> = output_image.pixels().map(|pixel| &pixel.0[0..3]).flatten().map(|n| f32::from(*n)).collect();
    let data = Array2::from_shape_vec((output_image.pixels().len(), 3), data).unwrap();
    let num_colors = cli.num_colors.map(NonZero::get).unwrap_or(8);
    let mut kmeans = KMeans::new(num_colors).with_euclidean(true);
    let clusters = kmeans.train(data.view(), None).expect("failed to train KMeans");
    let centroids = kmeans.centroids().unwrap();

    for (index, cluster) in clusters.into_iter().enumerate() {
        let r = centroids.get((index, 0)).unwrap().floor() as u8;
        let g = centroids.get((index, 1)).unwrap().floor() as u8;
        let b = centroids.get((index, 2)).unwrap().floor() as u8;
        let color = Rgb([r, g, b]);
        for pixel_index in cluster {
            let y = pixel_index as u32 / width;
            let x = pixel_index as u32 % width;
            output_image.put_pixel(x, y, color);
        }
    }

    let output_path = cli.output.unwrap_or(PathBuf::from("output.bmp"));
    output_image.save_with_format(output_path, ImageFormat::Bmp).expect("failed to save output image");
}

use image::{DynamicImage, GenericImageView, imageops::FilterType};

use super::filter::{Filter, FilterMode};

pub struct ImageProcessor;

impl ImageProcessor {
    pub fn load(path: impl AsRef<std::path::Path>) -> image::ImageResult<DynamicImage> {
        image::open(path)
    }

    pub fn process(image: &DynamicImage, width: u32, height: u32, filter: Filter) -> DynamicImage {
        match filter.mode {
            FilterMode::Cover => image.resize_to_fill(width, height, FilterType::Lanczos3),

            FilterMode::Contain => image.resize(width, height, FilterType::Lanczos3),

            FilterMode::Fill => image.resize_exact(width, height, FilterType::Lanczos3),

            FilterMode::Center => Self::center(image, width, height),

            FilterMode::ScaleDown => {
                let (source_width, source_height) = image.dimensions();

                if source_width > width || source_height > height {
                    image.resize(width, height, FilterType::Lanczos3)
                } else {
                    image.clone()
                }
            }

            FilterMode::Tile => Self::tile(image, width, height),
        }
    }

    fn center(image: &DynamicImage, width: u32, height: u32) -> DynamicImage {
        let mut output = DynamicImage::new_rgba8(width, height);

        let (source_width, source_height) = image.dimensions();

        let x = (width as i64 - source_width as i64) / 2;
        let y = (height as i64 - source_height as i64) / 2;

        image::imageops::overlay(&mut output, image, x, y);

        output
    }

    fn tile(image: &DynamicImage, width: u32, height: u32) -> DynamicImage {
        let source = image.to_rgba8();
        let (source_width, source_height) = source.dimensions();

        let mut output = image::RgbaImage::new(width, height);

        for y in (0..height).step_by(source_height as usize) {
            for x in (0..width).step_by(source_width as usize) {
                image::imageops::overlay(&mut output, &source, x as i64, y as i64);
            }
        }

        DynamicImage::ImageRgba8(output)
    }
}

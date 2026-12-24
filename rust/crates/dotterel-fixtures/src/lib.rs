//! Generated test images. Nothing here is a photo, and nothing here depends on
//! `dotterel-core`.

use image::{Rgb, RgbImage};

/// A left-to-right black-to-white gradient.
pub fn gradient(width: u32, height: u32) -> RgbImage {
    let span = width.saturating_sub(1).max(1);
    RgbImage::from_fn(width, height, |x, _| {
        let v = (x * 255 / span) as u8;
        Rgb([v, v, v])
    })
}

/// Vertical bars of the six primaries and secondaries.
pub fn color_bars(width: u32, height: u32) -> RgbImage {
    const BARS: [[u8; 3]; 6] = [
        [255, 0, 0],
        [255, 255, 0],
        [0, 255, 0],
        [0, 255, 255],
        [0, 0, 255],
        [255, 0, 255],
    ];
    RgbImage::from_fn(width, height, |x, _| {
        Rgb(BARS[(x as usize * BARS.len() / width.max(1) as usize).min(BARS.len() - 1)])
    })
}

/// Black on the left half, white on the right: one sharp vertical edge.
pub fn step(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            Rgb([0, 0, 0])
        } else {
            Rgb([255, 255, 255])
        }
    })
}

/// A flat colour.
pub fn flat(width: u32, height: u32, rgb: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(width, height, Rgb(rgb))
}

/// Fully transparent on the left half, opaque white on the right.
pub fn half_transparent(width: u32, height: u32) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            image::Rgba([255, 0, 0, 0])
        } else {
            image::Rgba([255, 255, 255, 255])
        }
    })
}

/// Any image encoded as PNG bytes.
pub fn png_of(image: &image::DynamicImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("encoding a PNG in memory cannot fail");
    out.into_inner()
}

/// The image encoded as PNG bytes.
pub fn png(image: &RgbImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("encoding a PNG in memory cannot fail");
    out.into_inner()
}

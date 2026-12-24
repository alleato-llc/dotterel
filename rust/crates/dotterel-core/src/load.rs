//! Decoding. The input is untrusted: its dimensions are capped before any
//! pixels are allocated, and every decode goes through [`decode`].

use std::io::Cursor;

use image::{ImageDecoder, ImageReader, Limits};

use crate::color::byte_to_linear;
use crate::raster::Raster;
use crate::{Error, Result};

/// The largest side an input image may have.
pub const MAX_SIDE: u32 = 16_384;
/// The most memory a decoder may allocate.
const MAX_ALLOC: u64 = 1 << 30;

/// A decoded image, ready to render as many times as needed.
#[derive(Clone, Debug)]
pub struct Image {
    raster: Raster,
}

impl Image {
    pub fn width(&self) -> usize {
        self.raster.width()
    }

    pub fn height(&self) -> usize {
        self.raster.height()
    }

    pub fn raster(&self) -> &Raster {
        &self.raster
    }

    pub fn from_raster(raster: Raster) -> Self {
        Image { raster }
    }

    /// A copy no larger than `max_side` on its long side (area-averaged), for
    /// previews that render many times: a terminal preview never needs more.
    pub fn shrunk(&self, max_side: usize) -> Image {
        let (w, h) = (self.width(), self.height());
        let long = w.max(h);
        if long <= max_side {
            return self.clone();
        }
        let scale = max_side as f64 / long as f64;
        let nw = ((w as f64 * scale).round() as usize).max(1);
        let nh = ((h as f64 * scale).round() as usize).max(1);
        Image {
            raster: self.raster.resample(nw, nh),
        }
    }
}

/// Decodes PNG, JPEG, GIF (first frame), WebP, BMP or TIFF bytes, applying
/// the EXIF orientation.
pub fn decode(bytes: &[u8]) -> Result<Image> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| Error::Decode(e.to_string()))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(decode_error)?;
    let (width, height) = decoder.dimensions();
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::ImageTooLarge {
            width,
            height,
            limit: MAX_SIDE,
        });
    }
    let orientation = decoder.orientation().ok();
    let mut image = image::DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    if let Some(o) = orientation {
        image.apply_orientation(o);
    }
    if image.width() == 0 || image.height() == 0 {
        return Err(Error::EmptyImage);
    }
    let rgba = image.to_rgba8();
    let pixels = rgba
        .pixels()
        .map(|p| {
            let a = p.0[3] as f32 / 255.0;
            [
                byte_to_linear(p.0[0]) * a,
                byte_to_linear(p.0[1]) * a,
                byte_to_linear(p.0[2]) * a,
                a,
            ]
        })
        .collect();
    Ok(Image {
        raster: Raster::new(rgba.width() as usize, rgba.height() as usize, pixels),
    })
}

fn decode_error(e: image::ImageError) -> Error {
    match e {
        image::ImageError::Limits(_) => Error::DecodeLimit { limit: MAX_SIDE },
        other => Error::Decode(other.to_string()),
    }
}

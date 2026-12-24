//! A decoded image in linear light with premultiplied alpha, and the one
//! resampler everything goes through.

use crate::color::Lin;

/// Linear RGB with premultiplied alpha.
pub type Px = [f32; 4];

#[derive(Clone, Debug)]
pub struct Raster {
    width: usize,
    height: usize,
    pixels: Vec<Px>,
}

impl Raster {
    pub fn new(width: usize, height: usize, pixels: Vec<Px>) -> Self {
        assert_eq!(pixels.len(), width * height);
        Raster {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn pixels(&self) -> &[Px] {
        &self.pixels
    }

    /// Area-averaged resize to `width × height`: each output pixel is the
    /// mean of the source area it covers (fractional pixels weighted), which
    /// is exact for the downscaling this is mostly used for and a smooth box
    /// filter when enlarging. Separable: rows first, then columns.
    pub fn resample(&self, width: usize, height: usize) -> Raster {
        assert!(width > 0 && height > 0);
        let horizontal = weights(self.width, width);
        let vertical = weights(self.height, height);
        let mut mid = vec![[0.0f32; 4]; width * self.height];
        for y in 0..self.height {
            let row = &self.pixels[y * self.width..(y + 1) * self.width];
            for (x, taps) in horizontal.iter().enumerate() {
                mid[y * width + x] = mix(taps.iter().map(|&(i, w)| (row[i], w)));
            }
        }
        let mut out = vec![[0.0f32; 4]; width * height];
        for (y, taps) in vertical.iter().enumerate() {
            for x in 0..width {
                out[y * width + x] = mix(taps.iter().map(|&(i, w)| (mid[i * width + x], w)));
            }
        }
        Raster::new(width, height, out)
    }

    /// The image composited over `background` (linear), dropping alpha.
    pub fn flatten(&self, background: Lin) -> Vec<Lin> {
        self.pixels
            .iter()
            .map(|p| {
                let t = 1.0 - p[3];
                [
                    p[0] + background[0] * t,
                    p[1] + background[1] * t,
                    p[2] + background[2] * t,
                ]
            })
            .collect()
    }
}

/// Area-averaged resize of a single-channel `w × h` image.
pub fn resample_gray(values: &[f32], w: usize, h: usize, nw: usize, nh: usize) -> Vec<f32> {
    let horizontal = weights(w, nw);
    let vertical = weights(h, nh);
    let mut mid = vec![0.0f32; nw * h];
    for y in 0..h {
        for (x, taps) in horizontal.iter().enumerate() {
            mid[y * nw + x] = taps.iter().map(|&(i, wt)| values[y * w + i] * wt).sum();
        }
    }
    let mut out = vec![0.0f32; nw * nh];
    for (y, taps) in vertical.iter().enumerate() {
        for x in 0..nw {
            out[y * nw + x] = taps.iter().map(|&(i, wt)| mid[i * nw + x] * wt).sum();
        }
    }
    out
}

fn mix(taps: impl Iterator<Item = (Px, f32)>) -> Px {
    let mut acc = [0.0f32; 4];
    for (p, w) in taps {
        for c in 0..4 {
            acc[c] += p[c] * w;
        }
    }
    acc
}

/// For each of `to` output positions, the source indices it covers and their
/// weights (summing to 1).
fn weights(from: usize, to: usize) -> Vec<Vec<(usize, f32)>> {
    let scale = from as f64 / to as f64;
    (0..to)
        .map(|i| {
            let (start, end) = (i as f64 * scale, (i + 1) as f64 * scale);
            let mut taps = Vec::new();
            let mut j = start.floor() as usize;
            while (j as f64) < end && j < from {
                let covered = (end.min(j as f64 + 1.0) - start.max(j as f64)).max(0.0);
                if covered > 0.0 {
                    taps.push((j, (covered / scale) as f32));
                }
                j += 1;
            }
            taps
        })
        .collect()
}

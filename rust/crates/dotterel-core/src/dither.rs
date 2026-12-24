//! Dithering: spread the error of snapping a value to a few levels (ramp
//! characters, dots on or off, palette colours) so tones survive.

use crate::color::Lin;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Dither {
    #[default]
    None,
    FloydSteinberg,
    Atkinson,
    Bayer4,
    Bayer8,
}

impl Dither {
    pub const ALL: [Dither; 5] = [
        Dither::None,
        Dither::FloydSteinberg,
        Dither::Atkinson,
        Dither::Bayer4,
        Dither::Bayer8,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Dither::None => "none",
            Dither::FloydSteinberg => "floyd-steinberg",
            Dither::Atkinson => "atkinson",
            Dither::Bayer4 => "bayer4",
            Dither::Bayer8 => "bayer8",
        }
    }

    /// `(dx, dy, weight)` for the error-diffusion kinds.
    fn kernel(self) -> &'static [(isize, isize, f32)] {
        match self {
            Dither::FloydSteinberg => &[
                (1, 0, 7.0 / 16.0),
                (-1, 1, 3.0 / 16.0),
                (0, 1, 5.0 / 16.0),
                (1, 1, 1.0 / 16.0),
            ],
            // Atkinson diffuses only 6/8 of the error: lighter, crisper.
            Dither::Atkinson => &[
                (1, 0, 0.125),
                (2, 0, 0.125),
                (-1, 1, 0.125),
                (0, 1, 0.125),
                (1, 1, 0.125),
                (0, 2, 0.125),
            ],
            _ => &[],
        }
    }

    /// Threshold offset in -0.5..0.5 at (x, y) for the ordered kinds.
    fn ordered(self, x: usize, y: usize) -> Option<f32> {
        let n = match self {
            Dither::Bayer4 => 4,
            Dither::Bayer8 => 8,
            _ => return None,
        };
        Some((bayer(x % n, y % n, n) as f32 + 0.5) / (n * n) as f32 - 0.5)
    }
}

/// The Bayer matrix entry, built recursively from the 2×2 one.
fn bayer(x: usize, y: usize, n: usize) -> usize {
    if n == 1 {
        return 0;
    }
    let half = n / 2;
    let quadrant = [0, 2, 3, 1][(y / half) * 2 + (x / half)];
    4 * bayer(x % half, y % half, half) + quadrant
}

/// Snaps each value in `values` (0..=1, `w × h`, row-major) to one of
/// `levels` evenly spaced levels and returns the level indices.
pub fn levels(values: &[f32], w: usize, h: usize, levels: usize, dither: Dither) -> Vec<usize> {
    let top = (levels.max(1) - 1) as f32;
    let snap = |v: f32| (v.clamp(0.0, 1.0) * top).round() as usize;
    if top == 0.0 {
        return vec![0; values.len()];
    }
    if dither.ordered(0, 0).is_some() {
        return values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let offset = dither.ordered(i % w, i / w).unwrap_or(0.0);
                snap(v + offset / top)
            })
            .collect();
    }
    let mut work = values.to_vec();
    let mut out = vec![0; values.len()];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let level = snap(work[i]);
            out[i] = level;
            let error = work[i] - level as f32 / top;
            for &(dx, dy, weight) in dither.kernel() {
                let (nx, ny) = (x as isize + dx, y + dy as usize);
                if nx >= 0 && (nx as usize) < w && ny < h {
                    work[ny * w + nx as usize] += error * weight;
                }
            }
        }
    }
    out
}

/// Snaps each present colour in `field` with `snap`, diffusing the error to
/// present neighbours (or offsetting by the ordered matrix).
pub fn diffuse_colors(
    field: &mut [Option<Lin>],
    w: usize,
    h: usize,
    dither: Dither,
    snap: impl Fn(Lin) -> Lin,
) {
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let Some(c) = field[i] else { continue };
            let target = match dither.ordered(x, y) {
                // A fixed spread: about one step of the 256-colour cube.
                Some(offset) => c.map(|v| (v + offset * 0.15).clamp(0.0, 1.0)),
                None => c,
            };
            let snapped = snap(target);
            field[i] = Some(snapped);
            let error = [c[0] - snapped[0], c[1] - snapped[1], c[2] - snapped[2]];
            for &(dx, dy, weight) in dither.kernel() {
                let (nx, ny) = (x as isize + dx, y + dy as usize);
                if nx >= 0 && (nx as usize) < w && ny < h {
                    if let Some(n) = &mut field[ny * w + nx as usize] {
                        for k in 0..3 {
                            n[k] = (n[k] + error[k] * weight).clamp(0.0, 1.0);
                        }
                    }
                }
            }
        }
    }
}

//! Tone and colour adjustments, applied in Oklab so "brighter" and "more
//! contrast" mean what the eye expects and hue is left alone.

use crate::color::{from_oklab, to_oklab, Lin};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adjust {
    /// Added to lightness: -1..=1, 0 is unchanged.
    pub brightness: f32,
    /// Lightness spread around mid-gray: 0..=4, 1 is unchanged.
    pub contrast: f32,
    /// Lightness gamma: 0.1..=10, 1 is unchanged; above 1 lifts shadows.
    pub gamma: f32,
    /// Chroma scale: 0..=4, 1 is unchanged, 0 is grayscale.
    pub saturation: f32,
    /// Flip lightness (keeping hue): for dark-on-light viewers.
    pub invert: bool,
}

impl Default for Adjust {
    fn default() -> Self {
        Adjust {
            brightness: 0.0,
            contrast: 1.0,
            gamma: 1.0,
            saturation: 1.0,
            invert: false,
        }
    }
}

impl Adjust {
    pub fn is_identity(&self) -> bool {
        *self == Adjust::default()
    }

    /// `(name, allowed range text, lo, hi, value)` for each numeric field.
    pub fn ranges(&self) -> [(&'static str, &'static str, f32, f32, f32); 4] {
        [
            ("brightness", "between -1 and 1", -1.0, 1.0, self.brightness),
            ("contrast", "between 0 and 4", 0.0, 4.0, self.contrast),
            ("gamma", "between 0.1 and 10", 0.1, 10.0, self.gamma),
            ("saturation", "between 0 and 4", 0.0, 4.0, self.saturation),
        ]
    }

    /// The adjusted colour, in Oklab.
    pub fn apply_lab(&self, c: Lin) -> [f32; 3] {
        let [mut l, a, b] = to_oklab(c);
        if self.is_identity() {
            return [l, a, b];
        }
        l = (l + self.brightness).clamp(0.0, 1.0);
        l = ((l - 0.5) * self.contrast + 0.5).clamp(0.0, 1.0);
        if self.gamma != 1.0 {
            l = l.powf(1.0 / self.gamma);
        }
        if self.invert {
            l = 1.0 - l;
        }
        [l, a * self.saturation, b * self.saturation]
    }
}

/// Applies `adjust` to every pixel, returning linear colours and their
/// Oklab values (lightness is what the styles threshold on).
pub fn prepare(pixels: Vec<Lin>, adjust: &Adjust) -> (Vec<Lin>, Vec<[f32; 3]>) {
    if adjust.is_identity() {
        let lab = pixels.iter().map(|&c| to_oklab(c)).collect();
        return (pixels, lab);
    }
    let mut labs = Vec::with_capacity(pixels.len());
    let rgb = pixels
        .into_iter()
        .map(|c| {
            let lab = adjust.apply_lab(c);
            labs.push(lab);
            from_oklab(lab)
        })
        .collect();
    (rgb, labs)
}

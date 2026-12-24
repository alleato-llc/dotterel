//! Colour: sRGB ↔ linear light ↔ Oklab, the palettes, and quantizing a
//! canvas to one. All arithmetic on colour happens in linear light (mixing,
//! averaging) or Oklab (distance, lightness); never on sRGB bytes.

pub mod palette;

pub use palette::Palette;

use crate::Rgb;

/// Linear-light RGB, each channel 0..=1.
pub type Lin = [f32; 3];

/// How many colours the output may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorDepth {
    None,
    Ansi16,
    Ansi256,
    Truecolor,
}

impl ColorDepth {
    pub const ALL: [ColorDepth; 4] = [
        ColorDepth::None,
        ColorDepth::Ansi16,
        ColorDepth::Ansi256,
        ColorDepth::Truecolor,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ColorDepth::None => "none",
            ColorDepth::Ansi16 => "16",
            ColorDepth::Ansi256 => "256",
            ColorDepth::Truecolor => "truecolor",
        }
    }

    pub fn is_color(self) -> bool {
        self != ColorDepth::None
    }

    /// The palette this depth quantizes to when the user names none.
    pub fn default_palette(self) -> Option<&'static Palette> {
        match self {
            ColorDepth::None | ColorDepth::Truecolor => None,
            ColorDepth::Ansi16 => Some(palette::ansi16()),
            ColorDepth::Ansi256 => Some(palette::xterm256()),
        }
    }
}

/// Which part of a cell a single-colour style paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ColorTarget {
    /// The character takes the colour (classic coloured ASCII).
    #[default]
    Fg,
    /// The cell's background takes the colour.
    Bg,
    /// Both: styles that can fit two colours per cell do (glyph, braille);
    /// the others paint the background a dimmed copy of the foreground.
    Both,
}

impl ColorTarget {
    pub const ALL: [ColorTarget; 3] = [ColorTarget::Fg, ColorTarget::Bg, ColorTarget::Both];

    pub fn name(self) -> &'static str {
        match self {
            ColorTarget::Fg => "fg",
            ColorTarget::Bg => "bg",
            ColorTarget::Both => "both",
        }
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB byte → linear, through a table (decoding converts every pixel).
pub fn byte_to_linear(b: u8) -> f32 {
    use std::sync::OnceLock;
    static TABLE: OnceLock<[f32; 256]> = OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|i| srgb_to_linear(i as f32 / 255.0)))[b as usize]
}

pub fn to_linear(c: Rgb) -> Lin {
    [
        byte_to_linear(c.0),
        byte_to_linear(c.1),
        byte_to_linear(c.2),
    ]
}

pub fn to_rgb(c: Lin) -> Rgb {
    let b = |v: f32| (linear_to_srgb(v) * 255.0).round() as u8;
    Rgb(b(c[0]), b(c[1]), b(c[2]))
}

/// Oklab (L 0..=1, a and b roughly ±0.4), Björn Ottosson's matrices.
pub fn to_oklab(c: Lin) -> [f32; 3] {
    let [r, g, b] = c;
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

pub fn from_oklab(c: [f32; 3]) -> Lin {
    let [ll, a, b] = c;
    let l = ll + 0.396_337_78 * a + 0.215_803_76 * b;
    let m = ll - 0.105_561_346 * a - 0.063_854_17 * b;
    let s = ll - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l * l * l, m * m * m, s * s * s);
    [
        (4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s).clamp(0.0, 1.0),
        (-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s).clamp(0.0, 1.0),
        (-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s).clamp(0.0, 1.0),
    ]
}

/// Perceptual lightness (Oklab L) of a linear colour.
pub fn lightness(c: Lin) -> f32 {
    to_oklab(c)[0]
}

/// The canvas's colours, snapped to `palette`, spreading the error to
/// neighbouring cells when `dither` diffuses. Foregrounds and backgrounds are
/// two separate fields.
pub fn quantize(canvas: &mut crate::Canvas, palette: &Palette, dither: crate::dither::Dither) {
    let (w, h) = (canvas.width(), canvas.height());
    for pick in [
        (|c: &mut crate::Cell| &mut c.fg) as fn(&mut crate::Cell) -> &mut Option<Rgb>,
        |c: &mut crate::Cell| &mut c.bg,
    ] {
        let mut field: Vec<Option<Lin>> = canvas
            .cells_mut()
            .iter_mut()
            .map(|c| pick(c).map(to_linear))
            .collect();
        crate::dither::diffuse_colors(&mut field, w, h, dither, |c| palette.nearest_linear(c));
        for (cell, value) in canvas.cells_mut().iter_mut().zip(field) {
            *pick(cell) = value.map(|c| palette.nearest(to_rgb(c)));
        }
    }
}

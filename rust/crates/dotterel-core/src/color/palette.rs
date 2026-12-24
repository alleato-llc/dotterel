//! Named palettes. A palette is data: adding one adds no code.

use std::sync::OnceLock;

use super::{to_linear, to_oklab, Lin};
use crate::Rgb;

#[derive(Clone, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub description: &'static str,
    colors: Vec<Rgb>,
    lab: Vec<[f32; 3]>,
}

impl PartialEq for Palette {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Palette {
    fn new(name: &'static str, description: &'static str, colors: Vec<Rgb>) -> Self {
        let lab = colors.iter().map(|&c| to_oklab(to_linear(c))).collect();
        Palette {
            name,
            description,
            colors,
            lab,
        }
    }

    pub fn colors(&self) -> &[Rgb] {
        &self.colors
    }

    /// The index of the closest colour in Oklab.
    pub fn nearest_index_lab(&self, lab: [f32; 3]) -> usize {
        let mut best = (f32::INFINITY, 0);
        for (i, p) in self.lab.iter().enumerate() {
            let d = (p[0] - lab[0]).powi(2) + (p[1] - lab[1]).powi(2) + (p[2] - lab[2]).powi(2);
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }

    pub fn nearest(&self, c: Rgb) -> Rgb {
        self.colors[self.nearest_index_lab(to_oklab(to_linear(c)))]
    }

    pub fn nearest_linear(&self, c: Lin) -> Lin {
        to_linear(self.colors[self.nearest_index_lab(to_oklab(c))])
    }

    /// Every built-in palette.
    pub fn all() -> &'static [Palette] {
        static ALL: OnceLock<Vec<Palette>> = OnceLock::new();
        ALL.get_or_init(|| {
            vec![
                ansi16().clone(),
                xterm256().clone(),
                Palette::new(
                    "grayscale",
                    "black, white and the 24 xterm grays",
                    std::iter::once(Rgb(0, 0, 0))
                        .chain((0..24).map(|i| {
                            let v = 8 + 10 * i as u8;
                            Rgb(v, v, v)
                        }))
                        .chain(std::iter::once(Rgb(255, 255, 255)))
                        .collect(),
                ),
                Palette::new(
                    "gameboy",
                    "the original Game Boy's four greens",
                    hexes(&["0f380f", "306230", "8bac0f", "9bbc0f"]),
                ),
                Palette::new(
                    "cga",
                    "CGA palette 1, high intensity: black, cyan, magenta, white",
                    hexes(&["000000", "55ffff", "ff55ff", "ffffff"]),
                ),
                Palette::new(
                    "pico8",
                    "the PICO-8 fantasy console's sixteen colours",
                    hexes(&[
                        "000000", "1d2b53", "7e2553", "008751", "ab5236", "5f574f", "c2c3c7",
                        "fff1e8", "ff004d", "ffa300", "ffec27", "00e436", "29adff", "83769c",
                        "ff77a8", "ffccaa",
                    ]),
                ),
            ]
        })
    }

    pub fn named(name: &str) -> Option<&'static Palette> {
        Palette::all()
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
    }
}

fn hexes(list: &[&str]) -> Vec<Rgb> {
    list.iter()
        .map(|h| Rgb::parse_hex(h).expect("built-in palette colours are valid"))
        .collect()
}

/// xterm's default 16 colours. Real terminals substitute their theme's, so
/// what a viewer sees varies; this is what dotterel aims for and draws.
pub fn ansi16() -> &'static Palette {
    static P: OnceLock<Palette> = OnceLock::new();
    P.get_or_init(|| {
        Palette::new(
            "ansi16",
            "the 16 terminal colours (xterm defaults; your theme may differ)",
            hexes(&[
                "000000", "cd0000", "00cd00", "cdcd00", "0000ee", "cd00cd", "00cdcd", "e5e5e5",
                "7f7f7f", "ff0000", "00ff00", "ffff00", "5c5cff", "ff00ff", "00ffff", "ffffff",
            ]),
        )
    })
}

/// The xterm 256-colour palette *without* its first 16 entries: those are
/// the theme-dependent ANSI colours, so 256-colour output uses only the
/// fixed cube and gray ramp. Index i here is terminal colour 16 + i.
pub fn xterm256() -> &'static Palette {
    static P: OnceLock<Palette> = OnceLock::new();
    P.get_or_init(|| {
        const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let mut colors = Vec::with_capacity(240);
        for r in LEVELS {
            for g in LEVELS {
                for b in LEVELS {
                    colors.push(Rgb(r, g, b));
                }
            }
        }
        colors.extend((0..24).map(|i| {
            let v = 8 + 10 * i as u8;
            Rgb(v, v, v)
        }));
        Palette::new(
            "xterm256",
            "the xterm 6×6×6 colour cube and 24 grays",
            colors,
        )
    })
}

//! The bindings under the TypeScript package (`ts/`), and through it the
//! landing page's demo. They are one more frontend: they map options
//! to a `RenderForm`, let the core plan it, and return what the core draws.
//! Nothing here decides what is valid or how anything looks.
#![forbid(unsafe_code)]

use dotterel_core::color::{ColorDepth, ColorTarget, Palette};
use dotterel_core::dither::Dither;
use dotterel_core::export::Format;
use dotterel_core::files::{self, RenderForm};
use dotterel_core::load::{self, Image};
use dotterel_core::style::Style;
use dotterel_core::terminal::Terminal;
use wasm_bindgen::prelude::*;

/// The decoded picture is shrunk once to this long side: the widest grid
/// the page offers never needs more pixels, and re-rendering stays quick.
const WORKING_SIDE: usize = 1600;

/// A decoded image, kept between renders so a control change does not
/// decode the file again.
#[wasm_bindgen]
pub struct Picture {
    image: Image,
}

#[wasm_bindgen]
impl Picture {
    /// Decodes PNG, JPEG, GIF, WebP, BMP or TIFF bytes, with the core's limits.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Picture, JsError> {
        let image = load::decode(bytes).map_err(err)?;
        Ok(Picture {
            image: image.shrunk(WORKING_SIDE),
        })
    }

    /// Renders the picture as `format` ("text", "ansi", "png", "html" or
    /// "svg"). Every option may be left out (`undefined`), and then the core
    /// chooses, as it does for the CLI: the ramp style, 80 columns for text
    /// and 100 for drawn formats, no colour in text and 24-bit otherwise.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &self,
        format: &str,
        style: Option<String>,
        columns: Option<usize>,
        color: Option<String>,
        palette: Option<String>,
        target: Option<String>,
        dither: Option<String>,
        invert: Option<bool>,
    ) -> Result<Vec<u8>, JsError> {
        let form = RenderForm {
            input: Some("picture".into()),
            format: Some(named(Format::from_name(format), "format", format)?),
            style: match style {
                Some(s) => named(Style::from_name(&s), "style", &s)?,
                None => Style::default(),
            },
            width: columns,
            color: color
                .map(|c| {
                    named(
                        ColorDepth::ALL.into_iter().find(|d| d.name() == c),
                        "colour",
                        &c,
                    )
                })
                .transpose()?,
            palette,
            target: match target {
                Some(t) => named(
                    ColorTarget::ALL.into_iter().find(|x| x.name() == t),
                    "colour target",
                    &t,
                )?,
                None => ColorTarget::default(),
            },
            dither: dither
                .map(|d| {
                    named(
                        Dither::ALL.into_iter().find(|x| x.name() == d),
                        "dither",
                        &d,
                    )
                })
                .transpose()?,
            adjust: dotterel_core::adjust::Adjust {
                invert: invert.unwrap_or(false),
                ..Default::default()
            },
            ..RenderForm::default()
        };
        let plan = form.plan(&Terminal::default()).map_err(err)?;
        let canvas = files::render_image(&self.image, &plan).map_err(err)?;
        files::encode(&canvas, &plan).map_err(err)
    }
}

/// The styles, one `name<TAB>description<TAB>needs` line each, so the page's
/// menu comes from the engine rather than a copy of it.
#[wasm_bindgen]
pub fn styles() -> String {
    Style::ALL
        .iter()
        .map(|s| format!("{}\t{}\t{}", s.name(), s.description(), s.needs()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The built-in palettes, one `name<TAB>description` line each.
#[wasm_bindgen]
pub fn palettes() -> String {
    Palette::all()
        .iter()
        .map(|p| format!("{}\t{}", p.name, p.description))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The dithering methods, by name.
#[wasm_bindgen]
pub fn dithers() -> String {
    Dither::ALL.map(Dither::name).join("\n")
}

fn named<T>(found: Option<T>, what: &str, name: &str) -> Result<T, JsError> {
    found.ok_or_else(|| JsError::new(&format!("unknown {what} {name:?}")))
}

fn err(e: dotterel_core::Error) -> JsError {
    JsError::new(&e.to_string())
}

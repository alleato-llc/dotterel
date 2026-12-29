//! The window's state and behaviour, with no iced runtime in sight.
//!
//! [`App::step`] applies a [`Message`] and returns the [`Effect`]s it calls
//! for: decoding, rendering and saving are [`Job`]s run off the UI thread by
//! `main.rs` (or inline by the tests). Every rule about what a request means
//! is dotterel-core's: the app builds a [`RenderForm`] from its controls and
//! asks the core to plan it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use dotterel_core::adjust::Adjust;
use dotterel_core::color::{ColorDepth, ColorTarget, Palette};
use dotterel_core::dither::Dither;
use dotterel_core::export::{ansi, png, text, ExportOptions};
use dotterel_core::files::{self, Plan, RenderForm};
use dotterel_core::font::{self, CellFont};
use dotterel_core::load::Image;
use dotterel_core::render::DEFAULT_EDGE_THRESHOLD;
use dotterel_core::storage::Disk;
use dotterel_core::style::Style;
use dotterel_core::terminal::Terminal;
use dotterel_core::{report, Canvas};
use iced::window;
use rime::theme::{BuiltinTheme, Chrome, Palette as Theme};
use rime::widgets::{Rgba, Texture};

/// The theme that follows the operating system's light/dark appearance.
pub const SYSTEM_THEME: &str = "System";

/// The named themes the picker offers. rime ships more (its retro ones, say
/// `BuiltinTheme::Windows95`): add one here to offer it.
pub const OFFERED: &[BuiltinTheme] = &[
    BuiltinTheme::Dracula,
    BuiltinTheme::Nord,
    BuiltinTheme::GruvboxDark,
    BuiltinTheme::SolarizedDark,
    BuiltinTheme::SolarizedLight,
    BuiltinTheme::GitHubLight,
    BuiltinTheme::NeonNights,
    BuiltinTheme::Phosphor,
    BuiltinTheme::MacOsLight,
    BuiltinTheme::MacOsDark,
];

/// The names the theme picker offers: "System" first, then [`OFFERED`].
pub fn theme_names() -> Vec<&'static str> {
    std::iter::once(SYSTEM_THEME)
        .chain(OFFERED.iter().map(|theme| theme.name()))
        .collect()
}

/// The columns slider's range.
pub const MIN_COLUMNS: usize = 10;
pub const MAX_COLUMNS: usize = 400;
/// Font sizes the export stepper offers.
pub const MIN_FONT: f32 = 6.0;
pub const MAX_FONT: f32 = 48.0;
/// The preview's longest side in pixels. A wide grid at a large font would
/// make a texture the GPU refuses; past this the preview is drawn by the
/// same renderer at a smaller font. Saving always uses the chosen size.
pub const PREVIEW_MAX: usize = 4096;

/// A style in the style picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleChoice(pub Style);

impl StyleChoice {
    pub fn all() -> Vec<StyleChoice> {
        Style::ALL.into_iter().map(StyleChoice).collect()
    }
}

impl std::fmt::Display for StyleChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.name())
    }
}

/// A palette in the palette picker; `None` is the colour depth's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaletteChoice(pub Option<&'static str>);

impl PaletteChoice {
    pub fn all() -> Vec<PaletteChoice> {
        std::iter::once(PaletteChoice(None))
            .chain(Palette::all().iter().map(|p| PaletteChoice(Some(p.name))))
            .collect()
    }
}

impl std::fmt::Display for PaletteChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.unwrap_or("default"))
    }
}

/// A dithering in the dither picker; `None` is the style's own default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DitherChoice(pub Option<Dither>);

impl DitherChoice {
    pub fn all() -> Vec<DitherChoice> {
        std::iter::once(DitherChoice(None))
            .chain(Dither::ALL.into_iter().map(|d| DitherChoice(Some(d))))
            .collect()
    }
}

impl std::fmt::Display for DitherChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.map(Dither::name).unwrap_or("style default"))
    }
}

/// The controls that shape the art.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub style: Style,
    pub columns: usize,
    pub color: ColorDepth,
    pub palette: Option<&'static str>,
    pub target: ColorTarget,
    /// `--chars`; empty means the style's default.
    pub chars: String,
    pub dither: Option<Dither>,
    pub adjust: Adjust,
    pub edge_threshold: f32,
    pub font_size: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            style: Style::Ramp,
            columns: 120,
            color: ColorDepth::Truecolor,
            palette: None,
            target: ColorTarget::Fg,
            chars: String::new(),
            dither: None,
            adjust: Adjust::default(),
            edge_threshold: DEFAULT_EDGE_THRESHOLD,
            font_size: font::DEFAULT_SIZE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Good,
    Bad,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feedback {
    pub tone: Tone,
    pub text: String,
}

impl Feedback {
    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Feedback {
            tone,
            text: text.into(),
        }
    }
}

/// A finished render: the canvas and its picture.
#[derive(Debug)]
pub struct Rendered {
    pub canvas: Canvas,
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub millis: u128,
}

/// What the preview shows.
#[derive(Clone, Debug)]
pub struct Preview {
    pub texture: Texture,
    pub canvas: Arc<Canvas>,
    pub width: u32,
    pub height: u32,
    pub millis: u128,
}

#[derive(Clone, Debug)]
pub enum Message {
    Theme(&'static str),
    SystemAppearance(bool),
    WindowOpened(window::Id),
    Material(bool),
    DragWindow,

    FileHovered,
    FileHoverEnded,
    FileDropped(PathBuf),
    Open,
    Loaded(PathBuf, Result<Arc<Image>, String>),

    Style(StyleChoice),
    Columns(f32),
    Color(ColorDepth),
    Palette(PaletteChoice),
    Target(ColorTarget),
    Chars(String),
    Dither(DitherChoice),
    EdgeThreshold(f32),
    Brightness(f32),
    Contrast(f32),
    Gamma(f32),
    Saturation(f32),
    Invert,
    ResetAdjust,
    FontSmaller,
    FontLarger,

    Rendered(u64, Arc<Result<Rendered, String>>),
    Save,
    Saved(Result<String, String>),
    CopyText,
    CopyAnsi,
}

/// Work for `main.rs` to do.
#[derive(Debug)]
pub enum Effect {
    Job(Job),
    Copy(String),
    ApplyMaterial(window::Id),
    DragWindow(window::Id),
}

/// Blocking work, run on its own thread.
#[derive(Debug)]
pub enum Job {
    Load(PathBuf),
    Render {
        generation: u64,
        image: Arc<Image>,
        plan: Box<Plan>,
    },
    Save {
        image: Arc<Image>,
        plan: Box<Plan>,
    },
}

impl Job {
    pub fn run(self) -> Message {
        match self {
            Job::Load(path) => {
                let result = files::open_with(&Disk, &path)
                    .map(Arc::new)
                    .map_err(|e| e.to_string());
                Message::Loaded(path, result)
            }
            Job::Render {
                generation,
                image,
                plan,
            } => Message::Rendered(generation, Arc::new(render(&image, &plan))),
            Job::Save { image, plan } => Message::Saved(
                files::save_with(&Disk, &image, &plan)
                    .map(|outcome| report::rendered(&outcome).join(" "))
                    .map_err(|e| e.to_string()),
            ),
        }
    }
}

/// The canvas and its picture, at a font that keeps the picture within
/// [`PREVIEW_MAX`].
fn render(image: &Image, plan: &Plan) -> Result<Rendered, String> {
    let start = Instant::now();
    let canvas = files::render_image(image, plan).map_err(|e| e.to_string())?;
    let cell = CellFont::new(plan.export.font_size);
    let longest = (canvas.width() * cell.width).max(canvas.height() * cell.height);
    let scale = (PREVIEW_MAX as f32 / longest.max(1) as f32).min(1.0);
    let export = ExportOptions {
        font_size: (plan.export.font_size * scale).max(4.0),
        ..plan.export
    };
    let picture = png::draw(&canvas, &export);
    Ok(Rendered {
        width: picture.width(),
        height: picture.height(),
        rgba: picture.into_raw(),
        canvas,
        millis: start.elapsed().as_millis(),
    })
}

/// The file dialogs, behind a trait so tests can answer them.
pub trait Dialogs {
    fn open(&self, title: &str) -> Option<PathBuf>;
    fn save(&self, title: &str, suggested: &Path) -> Option<PathBuf>;
}

pub struct App {
    dialogs: Box<dyn Dialogs>,
    theme_file: Option<PathBuf>,
    pub theme_name: &'static str,
    system_dark: bool,
    /// The OS material is behind the content (macOS, System theme).
    material: bool,
    window: Option<window::Id>,
    /// Whether the window has no system title bar (the header is the bar).
    pub unified_title_bar: bool,

    pub settings: Settings,
    pub input: Option<PathBuf>,
    pub image: Option<Arc<Image>>,
    pub loading: bool,
    pub preview: Option<Preview>,
    pub feedback: Option<Feedback>,
    pub drop_hover: bool,

    /// The generation of the render in flight (or last finished).
    generation: u64,
    pub rendering: bool,
    /// Settings changed while a render was in flight: render again after.
    stale: bool,
}

impl App {
    /// A fresh window. `theme_file`, if given, is read now and written when
    /// the theme changes.
    pub fn new(dialogs: Box<dyn Dialogs>, theme_file: Option<PathBuf>) -> Self {
        let saved = theme_file
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok());
        let theme_name = saved
            .and_then(|name| theme_names().into_iter().find(|n| *n == name.trim()))
            .unwrap_or(SYSTEM_THEME);
        App {
            dialogs,
            theme_file,
            theme_name,
            system_dark: false,
            material: false,
            window: None,
            unified_title_bar: crate::native::UNIFIED_TITLE_BAR,
            settings: Settings::default(),
            input: None,
            image: None,
            loading: false,
            preview: None,
            feedback: None,
            drop_hover: false,
            generation: 0,
            rendering: false,
            stale: false,
        }
    }

    pub fn palette(&self) -> Theme {
        if self.theme_name == SYSTEM_THEME {
            return if self.system_dark {
                rime::theme::MACOS_DARK
            } else {
                rime::theme::MACOS_LIGHT
            };
        }
        OFFERED
            .iter()
            .find(|theme| theme.name() == self.theme_name)
            .map_or(rime::theme::MACOS_LIGHT, |theme| theme.palette())
    }

    /// The shape that goes with the palette: rime's own but for a retro theme.
    pub fn chrome(&self) -> Chrome {
        Chrome::for_theme(self.theme_name)
    }

    /// Whether the OS material shows through (System theme only: a named
    /// theme paints its own background).
    pub fn translucent(&self) -> bool {
        self.material && self.theme_name == SYSTEM_THEME
    }

    /// The request the controls describe, as the core plans it.
    pub fn plan(&self, output: Option<PathBuf>) -> Result<Plan, String> {
        let s = &self.settings;
        RenderForm {
            input: self.input.clone(),
            format: output
                .is_none()
                .then_some(dotterel_core::export::Format::Png),
            output,
            style: s.style,
            width: Some(s.columns),
            color: Some(s.color),
            palette: s.palette.map(str::to_string),
            target: s.target,
            chars: (!s.chars.is_empty()).then(|| s.chars.clone()),
            dither: s.dither,
            adjust: s.adjust,
            edge_threshold: Some(s.edge_threshold),
            font_size: Some(s.font_size),
            // The save dialog has already asked about replacing a file.
            overwrite: true,
            ..RenderForm::default()
        }
        .plan(&Terminal::default())
        .map_err(|e| e.to_string())
    }

    /// The file name the save dialog suggests: the image's, as a PNG.
    pub fn suggested_output(&self) -> PathBuf {
        let input = self.input.clone().unwrap_or_else(|| "art.png".into());
        let stem = input
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "art".into());
        input.with_file_name(format!("{stem}-art.png"))
    }

    /// Apply a message and return the work it calls for.
    pub fn step(&mut self, message: Message) -> Vec<Effect> {
        let s = &mut self.settings;
        match message {
            // The controls: each changes the art, so each renders again.
            Message::Style(StyleChoice(style)) => s.style = style,
            Message::Columns(v) => s.columns = (v.round() as usize).clamp(MIN_COLUMNS, MAX_COLUMNS),
            Message::Color(depth) => s.color = depth,
            Message::Palette(PaletteChoice(name)) => s.palette = name,
            Message::Target(target) => s.target = target,
            Message::Chars(chars) => s.chars = chars,
            Message::Dither(DitherChoice(d)) => s.dither = d,
            Message::EdgeThreshold(v) => s.edge_threshold = v,
            Message::Brightness(v) => s.adjust.brightness = v,
            Message::Contrast(v) => s.adjust.contrast = v,
            Message::Gamma(v) => s.adjust.gamma = v,
            Message::Saturation(v) => s.adjust.saturation = v,
            Message::Invert => s.adjust.invert = !s.adjust.invert,
            Message::ResetAdjust => s.adjust = Adjust::default(),
            Message::FontSmaller => s.font_size = (s.font_size - 2.0).max(MIN_FONT),
            Message::FontLarger => s.font_size = (s.font_size + 2.0).min(MAX_FONT),
            other => return self.event(other),
        }
        self.rerender()
    }

    /// Everything that is not a control.
    fn event(&mut self, message: Message) -> Vec<Effect> {
        match message {
            Message::Theme(name) => {
                self.theme_name = name;
                if let Some(path) = &self.theme_file {
                    if let Some(dir) = path.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    let _ = std::fs::write(path, name);
                }
            }
            Message::SystemAppearance(dark) => self.system_dark = dark,
            Message::WindowOpened(id) => {
                self.window = Some(id);
                return vec![Effect::ApplyMaterial(id)];
            }
            Message::Material(applied) => self.material = applied,
            Message::DragWindow => {
                if let Some(id) = self.window {
                    return vec![Effect::DragWindow(id)];
                }
            }

            Message::FileHovered => self.drop_hover = true,
            Message::FileHoverEnded => self.drop_hover = false,
            Message::FileDropped(path) => {
                self.drop_hover = false;
                return self.load(path);
            }
            Message::Open => {
                if let Some(path) = self.dialogs.open("Choose an image") {
                    return self.load(path);
                }
            }
            Message::Loaded(path, result) => {
                self.loading = false;
                match result {
                    Ok(image) => {
                        self.input = Some(path);
                        self.image = Some(image);
                        self.preview = None;
                        self.feedback = None;
                        return self.rerender();
                    }
                    Err(e) => self.feedback = Some(Feedback::new(Tone::Bad, e)),
                }
            }

            Message::Rendered(generation, result) => return self.rendered(generation, result),
            Message::Save => return self.save(),
            Message::Saved(result) => {
                self.feedback = Some(match result {
                    Ok(line) => Feedback::new(Tone::Good, line),
                    Err(e) => Feedback::new(Tone::Bad, e),
                })
            }
            Message::CopyText => {
                if let Some(p) = &self.preview {
                    self.feedback =
                        Some(Feedback::new(Tone::Info, "Copied the art as plain text."));
                    return vec![Effect::Copy(text::to_text(&p.canvas))];
                }
            }
            Message::CopyAnsi => {
                if let Some(p) = &self.preview {
                    let depth = match self.settings.color {
                        ColorDepth::None => ColorDepth::Truecolor,
                        d => d,
                    };
                    self.feedback = Some(Feedback::new(
                        Tone::Info,
                        "Copied the art with ANSI colour codes, for a terminal.",
                    ));
                    return vec![Effect::Copy(ansi::to_ansi(&p.canvas, depth))];
                }
            }
            // The controls are handled in `step`.
            _ => {}
        }
        Vec::new()
    }

    fn load(&mut self, path: PathBuf) -> Vec<Effect> {
        self.loading = true;
        self.feedback = Some(Feedback::new(
            Tone::Info,
            format!("Opening {}…", name_of(&path)),
        ));
        vec![Effect::Job(Job::Load(path))]
    }

    /// Start a render of the current settings, or note that one is due
    /// once the render in flight finishes.
    fn rerender(&mut self) -> Vec<Effect> {
        let Some(image) = self.image.clone() else {
            return Vec::new();
        };
        let plan = match self.plan(None) {
            Ok(plan) => plan,
            Err(e) => {
                self.feedback = Some(Feedback::new(Tone::Bad, e));
                return Vec::new();
            }
        };
        if matches!(&self.feedback, Some(f) if f.tone == Tone::Bad) {
            self.feedback = None;
        }
        if self.rendering {
            self.stale = true;
            return Vec::new();
        }
        self.rendering = true;
        self.generation += 1;
        vec![Effect::Job(Job::Render {
            generation: self.generation,
            image,
            plan: Box::new(plan),
        })]
    }

    fn rendered(&mut self, generation: u64, result: Arc<Result<Rendered, String>>) -> Vec<Effect> {
        self.rendering = false;
        if generation == self.generation {
            match &*result {
                Ok(r) => {
                    if let Some(rgba) = Rgba::new(r.width, r.height, &r.rgba) {
                        self.preview = Some(Preview {
                            texture: Texture::new(rgba),
                            canvas: Arc::new(r.canvas.clone()),
                            width: r.width,
                            height: r.height,
                            millis: r.millis,
                        });
                    }
                }
                Err(e) => self.feedback = Some(Feedback::new(Tone::Bad, e.clone())),
            }
        }
        if std::mem::take(&mut self.stale) {
            return self.rerender();
        }
        Vec::new()
    }

    fn save(&mut self) -> Vec<Effect> {
        let Some(image) = self.image.clone() else {
            return Vec::new();
        };
        let Some(path) = self.dialogs.save("Save the art", &self.suggested_output()) else {
            return Vec::new();
        };
        match self.plan(Some(path.clone())) {
            Ok(plan) => {
                self.feedback = Some(Feedback::new(
                    Tone::Info,
                    format!("Saving {}…", name_of(&path)),
                ));
                vec![Effect::Job(Job::Save {
                    image,
                    plan: Box::new(plan),
                })]
            }
            Err(e) => {
                self.feedback = Some(Feedback::new(Tone::Bad, e));
                Vec::new()
            }
        }
    }

    /// "120×55 cells · 1200×1155 px · 34 ms", or what is happening instead.
    pub fn status(&self) -> String {
        if self.loading {
            return "Opening…".into();
        }
        match &self.preview {
            Some(p) => {
                let mut s = format!(
                    "{} · {}×{} px · {} ms",
                    report::size(p.canvas.width(), p.canvas.height()),
                    p.width,
                    p.height,
                    p.millis
                );
                if self.rendering {
                    s.push_str(" · rendering…");
                }
                s
            }
            None if self.rendering => "Rendering…".into(),
            None => String::new(),
        }
    }

    /// The open image's file name, for the header and status bar.
    pub fn input_name(&self) -> Option<String> {
        self.input.as_deref().map(name_of)
    }
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

//! The interface as plain state. Every rule about what a request means is
//! dotterel-core's: the app builds a [`RenderForm`] from its settings and the
//! preview's size, and asks the core to plan it.

use std::path::PathBuf;

use dotterel_core::adjust::Adjust;
use dotterel_core::color::{ColorDepth, ColorTarget, Palette};
use dotterel_core::dither::Dither;
use dotterel_core::export::Format;
use dotterel_core::files::{self, Plan, RenderForm};
use dotterel_core::load::Image;
use dotterel_core::render::{DEFAULT_EDGE_THRESHOLD, TERMINAL_CELL_ASPECT};
use dotterel_core::storage::Disk;
use dotterel_core::style::Style;
use dotterel_core::terminal::Terminal;
use dotterel_core::{report, Canvas, Error};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The previewed copy's longest side. A terminal preview is at most a few
/// hundred columns of a few pixels each; saving uses the full image.
pub const PREVIEW_SIDE: usize = 2048;

/// The rows of the settings panel, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Image,
    Style,
    Color,
    Palette,
    Target,
    Dither,
    Chars,
    EdgeThreshold,
    Brightness,
    Contrast,
    Gamma,
    Saturation,
    Invert,
    CellAspect,
    Save,
}

impl Control {
    pub const ALL: [Control; 15] = [
        Control::Image,
        Control::Style,
        Control::Color,
        Control::Palette,
        Control::Target,
        Control::Dither,
        Control::Chars,
        Control::EdgeThreshold,
        Control::Brightness,
        Control::Contrast,
        Control::Gamma,
        Control::Saturation,
        Control::Invert,
        Control::CellAspect,
        Control::Save,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Control::Image => "Image",
            Control::Style => "Style",
            Control::Color => "Colour",
            Control::Palette => "Palette",
            Control::Target => "Paint",
            Control::Dither => "Dither",
            Control::Chars => "Characters",
            Control::EdgeThreshold => "Edges",
            Control::Brightness => "Brightness",
            Control::Contrast => "Contrast",
            Control::Gamma => "Gamma",
            Control::Saturation => "Saturation",
            Control::Invert => "Invert",
            Control::CellAspect => "Cell aspect",
            Control::Save => "Save as",
        }
    }

    /// Typed into rather than stepped through.
    pub fn is_text(self) -> bool {
        matches!(self, Control::Image | Control::Chars | Control::Save)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub style: Style,
    pub color: ColorDepth,
    pub palette: Option<&'static str>,
    pub target: ColorTarget,
    pub chars: String,
    pub dither: Option<Dither>,
    pub adjust: Adjust,
    pub edge_threshold: f32,
    pub cell_aspect: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Good,
    Bad,
}

/// A text field being typed into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editing {
    pub control: Control,
    pub text: String,
}

pub struct App {
    terminal: Terminal,
    pub settings: Settings,
    pub input: Option<PathBuf>,
    image: Option<Image>,
    preview: Option<Image>,
    pub save_path: String,
    pub focus: usize,
    pub editing: Option<Editing>,
    pub panel: bool,
    pub message: Option<(Tone, String)>,
    /// A save that found the file already there: Enter again replaces it.
    confirm_replace: Option<PathBuf>,
    quit: bool,
    /// The last preview and what it was drawn from.
    canvas: Option<Canvas>,
    drawn_for: Option<(Settings, usize, usize, Option<PathBuf>)>,
}

/// Steps the arrow keys take through a numeric setting.
const STEP: f32 = 0.05;

fn cycle<T: Copy + PartialEq>(all: &[T], now: T, forward: bool) -> T {
    let i = all.iter().position(|x| *x == now).unwrap_or(0);
    let n = all.len();
    all[if forward {
        (i + 1) % n
    } else {
        (i + n - 1) % n
    }]
}

impl App {
    pub fn new(terminal: Terminal) -> Self {
        // Start at what the terminal shows (monochrome under NO_COLOR); the
        // Colour setting can still turn it on.
        let color = terminal.color_depth();
        App {
            terminal,
            settings: Settings {
                style: Style::Half,
                color,
                palette: None,
                target: ColorTarget::Fg,
                chars: String::new(),
                dither: None,
                adjust: Adjust::default(),
                edge_threshold: DEFAULT_EDGE_THRESHOLD,
                cell_aspect: TERMINAL_CELL_ASPECT,
            },
            input: None,
            image: None,
            preview: None,
            save_path: String::new(),
            focus: 1,
            editing: None,
            panel: true,
            message: None,
            confirm_replace: None,
            quit: false,
            canvas: None,
            drawn_for: None,
        }
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn focused(&self) -> Control {
        Control::ALL[self.focus]
    }

    pub fn canvas(&self) -> Option<&Canvas> {
        self.canvas.as_ref()
    }

    pub fn has_image(&self) -> bool {
        self.image.is_some()
    }

    fn say(&mut self, tone: Tone, text: impl Into<String>) {
        self.message = Some((tone, text.into()));
    }

    /// Decode `path` and make it the image. On failure the open image stays.
    pub fn open(&mut self, path: PathBuf) {
        match files::open_with(&Disk, &path) {
            Ok(image) => {
                self.preview = Some(image.shrunk(PREVIEW_SIDE));
                self.image = Some(image);
                if self.save_path.is_empty() {
                    let stem = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "art".into());
                    self.save_path = path
                        .with_file_name(format!("{stem}-art.png"))
                        .display()
                        .to_string();
                }
                self.input = Some(path);
                self.message = None;
            }
            Err(e) => self.say(Tone::Bad, e.to_string()),
        }
    }

    /// What the settings ask for, at `fit` cells or written to `output`.
    fn form(
        &self,
        fit: Option<(usize, usize)>,
        output: Option<PathBuf>,
        overwrite: bool,
    ) -> RenderForm {
        let s = &self.settings;
        RenderForm {
            input: self.input.clone(),
            // The preview is ANSI in this terminal, so it has its cells' shape.
            format: output.is_none().then_some(Format::Ansi),
            output,
            style: s.style,
            fit,
            color: Some(s.color),
            palette: s.palette.map(str::to_string),
            target: s.target,
            chars: (!s.chars.is_empty()).then(|| s.chars.clone()),
            dither: s.dither,
            adjust: s.adjust,
            cell_aspect: Some(s.cell_aspect),
            edge_threshold: Some(s.edge_threshold),
            overwrite,
            ..RenderForm::default()
        }
    }

    /// Bring the preview up to date for a `columns × rows` area. Cheap when
    /// nothing changed; a failed render keeps the last picture and says why.
    pub fn prepare(&mut self, columns: usize, rows: usize) {
        let key = (self.settings.clone(), columns, rows, self.input.clone());
        if self.drawn_for.as_ref() == Some(&key) {
            return;
        }
        self.drawn_for = Some(key);
        let Some(image) = &self.preview else { return };
        let result = self
            .form(Some((columns, rows)), None, false)
            .plan(&self.terminal)
            .and_then(|plan| files::render_image(image, &plan));
        match result {
            Ok(canvas) => {
                self.canvas = Some(canvas);
                if matches!(self.message, Some((Tone::Bad, _))) {
                    self.message = None;
                }
            }
            Err(e) => self.say(Tone::Bad, e.to_string()),
        }
    }

    /// Write the art, at the preview's size, to the save path.
    fn save(&mut self) {
        let Some(image) = &self.image else {
            self.say(Tone::Bad, "Open an image first.");
            return;
        };
        let path = PathBuf::from(self.save_path.trim());
        let overwrite = self.confirm_replace.take().as_ref() == Some(&path);
        let mut form = self.form(None, Some(path.clone()), overwrite);
        if let Some(c) = &self.canvas {
            form.width = Some(c.width());
        }
        let result = form
            .plan(&self.terminal)
            .and_then(|plan: Plan| files::save_with(&Disk, image, &plan));
        match result {
            Ok(outcome) => {
                let line = report::rendered(&outcome).join(" ");
                self.say(Tone::Good, line);
            }
            Err(Error::Exists(p)) => {
                self.say(
                    Tone::Bad,
                    format!(
                        "{} already exists. Press Enter again to replace it.",
                        p.display()
                    ),
                );
                self.confirm_replace = Some(path);
            }
            Err(e) => self.say(Tone::Bad, e.to_string()),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if self.editing.is_some() {
            self.edit_key(key);
            return;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Tab => self.panel = !self.panel,
            KeyCode::Up | KeyCode::Char('k') => {
                self.focus = (self.focus + Control::ALL.len() - 1) % Control::ALL.len()
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.focus = (self.focus + 1) % Control::ALL.len()
            }
            KeyCode::Left | KeyCode::Char('h') => self.change(false),
            KeyCode::Right | KeyCode::Char('l') => self.change(true),
            KeyCode::Char('s') => {
                self.focus = Control::ALL.len() - 1;
                self.start_edit();
            }
            KeyCode::Char('o') => {
                self.focus = 0;
                self.start_edit();
            }
            KeyCode::Enter | KeyCode::Char(' ') => match self.focused() {
                c if c.is_text() => self.start_edit(),
                Control::Invert => self.settings.adjust.invert = !self.settings.adjust.invert,
                _ => self.change(true),
            },
            KeyCode::Char('r') => {
                self.settings.adjust = Adjust::default();
                self.settings.cell_aspect = TERMINAL_CELL_ASPECT;
            }
            _ => {}
        }
    }

    fn start_edit(&mut self) {
        let control = self.focused();
        let text = match control {
            Control::Image => self
                .input
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            Control::Chars => self.settings.chars.clone(),
            Control::Save => self.save_path.clone(),
            _ => return,
        };
        self.editing = Some(Editing { control, text });
    }

    fn edit_key(&mut self, key: KeyEvent) {
        let Some(editing) = &mut self.editing else {
            return;
        };
        match key.code {
            KeyCode::Esc => self.editing = None,
            KeyCode::Backspace => {
                editing.text.pop();
            }
            KeyCode::Char(c) => editing.text.push(c),
            KeyCode::Enter => {
                let Editing { control, text } = self.editing.take().expect("editing");
                match control {
                    Control::Image => self.open(PathBuf::from(text.trim())),
                    Control::Chars => self.settings.chars = text,
                    Control::Save => {
                        if text != self.save_path {
                            self.confirm_replace = None;
                        }
                        self.save_path = text;
                        self.save();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Step the focused setting forward or back.
    fn change(&mut self, forward: bool) {
        let focused = self.focused();
        let s = &mut self.settings;
        let step = if forward { STEP } else { -STEP };
        match focused {
            Control::Style => s.style = cycle(&Style::ALL, s.style, forward),
            Control::Color => s.color = cycle(&ColorDepth::ALL, s.color, forward),
            Control::Palette => {
                let names: Vec<Option<&'static str>> = std::iter::once(None)
                    .chain(Palette::all().iter().map(|p| Some(p.name)))
                    .collect();
                s.palette = cycle(&names, s.palette, forward);
            }
            Control::Target => s.target = cycle(&ColorTarget::ALL, s.target, forward),
            Control::Dither => {
                let all: Vec<Option<Dither>> = std::iter::once(None)
                    .chain(Dither::ALL.into_iter().map(Some))
                    .collect();
                s.dither = cycle(&all, s.dither, forward);
            }
            Control::EdgeThreshold => {
                s.edge_threshold = (s.edge_threshold + step / 5.0).clamp(0.01, 1.0)
            }
            Control::Brightness => {
                s.adjust.brightness = (s.adjust.brightness + step).clamp(-1.0, 1.0)
            }
            Control::Contrast => {
                s.adjust.contrast = (s.adjust.contrast + step * 2.0).clamp(0.0, 4.0)
            }
            Control::Gamma => s.adjust.gamma = (s.adjust.gamma + step * 2.0).clamp(0.1, 10.0),
            Control::Saturation => {
                s.adjust.saturation = (s.adjust.saturation + step * 2.0).clamp(0.0, 4.0)
            }
            Control::Invert => s.adjust.invert = !s.adjust.invert,
            Control::CellAspect => s.cell_aspect = (s.cell_aspect + step / 2.0).clamp(0.3, 1.0),
            Control::Image | Control::Chars | Control::Save => {}
        }
    }

    /// The panel's value text for `control`.
    pub fn value(&self, control: Control) -> String {
        let s = &self.settings;
        let editing = self.editing.as_ref().filter(|e| e.control == control);
        if let Some(e) = editing {
            return format!("{}▏", e.text);
        }
        match control {
            Control::Image => self
                .input
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "press o to open".into()),
            Control::Style => s.style.name().into(),
            Control::Color => s.color.name().into(),
            Control::Palette => s.palette.unwrap_or("default").into(),
            Control::Target => s.target.name().into(),
            Control::Dither => s.dither.map(Dither::name).unwrap_or("style default").into(),
            Control::Chars => {
                if s.chars.is_empty() {
                    "default".into()
                } else {
                    s.chars.clone()
                }
            }
            Control::EdgeThreshold => format!("{:.2}", s.edge_threshold),
            Control::Brightness => format!("{:+.2}", s.adjust.brightness),
            Control::Contrast => format!("{:.2}", s.adjust.contrast),
            Control::Gamma => format!("{:.2}", s.adjust.gamma),
            Control::Saturation => format!("{:.2}", s.adjust.saturation),
            Control::Invert => if s.adjust.invert { "on" } else { "off" }.into(),
            Control::CellAspect => format!("{:.3}", s.cell_aspect),
            Control::Save => {
                let p = PathBuf::from(&self.save_path);
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "press s to save".into())
            }
        }
    }

    /// Whether `control` means anything with the current settings.
    pub fn relevant(&self, control: Control) -> bool {
        let s = &self.settings;
        match control {
            Control::Palette => s.color.is_color(),
            Control::Target => {
                s.color.is_color()
                    && matches!(
                        s.style,
                        Style::Ramp | Style::Edges | Style::Braille | Style::Glyph
                    )
            }
            Control::Chars => s.style.uses_chars(),
            Control::EdgeThreshold => s.style == Style::Edges,
            _ => true,
        }
    }
}

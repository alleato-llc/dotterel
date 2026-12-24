//! Drawing the [`App`]: the settings panel, the art, the key line.

use dotterel_core::color::ColorDepth;
use dotterel_core::export::ansi;
use dotterel_core::{Canvas, Rgb};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Widget, Wrap};
use ratatui::Frame;

use crate::app::{App, Control, Tone};

/// The settings panel's width.
pub const PANEL: u16 = 34;

pub fn render(app: &mut App, frame: &mut Frame) {
    let [main, keys] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(frame.area());
    let (panel, art) = if app.panel {
        let [panel, art] =
            Layout::horizontal([Constraint::Length(PANEL), Constraint::Min(1)]).areas(main);
        (Some(panel), art)
    } else {
        (None, main)
    };

    app.prepare(art.width.max(1) as usize, art.height.max(1) as usize);

    if let Some(panel) = panel {
        render_panel(app, panel, frame.buffer_mut());
    }
    match app.canvas() {
        Some(canvas) if app.has_image() => {
            ArtView {
                canvas,
                depth: app.settings.color,
            }
            .render(art, frame.buffer_mut());
        }
        _ => {
            Paragraph::new(vec![
                Line::from(""),
                Line::from("No image yet."),
                Line::from("Press o, type a path, and Enter."),
            ])
            .style(Style::default().fg(Color::Gray))
            .centered()
            .render(art, frame.buffer_mut());
        }
    }

    let status = match app.canvas() {
        Some(c) if app.has_image() => format!(
            " {}×{} · {} · {} ",
            c.width(),
            c.height(),
            app.settings.style.name(),
            app.settings.color.name()
        ),
        _ => " ".into(),
    };
    let help = if app.editing.is_some() {
        "type · ⏎ done · esc cancel"
    } else {
        "↑↓ select · ←→ change · ⏎ edit · o open · s save · r reset · tab panel · q quit"
    };
    Paragraph::new(Line::from(vec![
        Span::styled(status, Style::default().add_modifier(Modifier::REVERSED)),
        Span::raw(" "),
        Span::styled(help, Style::default().fg(Color::DarkGray)),
    ]))
    .render(keys, frame.buffer_mut());
}

fn render_panel(app: &App, area: Rect, buf: &mut Buffer) {
    let block = Block::default().borders(Borders::RIGHT).title(Span::styled(
        " dotterel ",
        Style::default().add_modifier(Modifier::BOLD),
    ));
    let inner = block.inner(area);
    block.render(area, buf);

    let mut lines = Vec::new();
    for (i, &control) in Control::ALL.iter().enumerate() {
        let focused = i == app.focus;
        let dim = !app.relevant(control);
        let mut style = Style::default();
        if dim {
            style = style.fg(Color::DarkGray);
        }
        if focused {
            style = style.add_modifier(Modifier::REVERSED);
        }
        let marker = if focused { "›" } else { " " };
        let value = app.value(control);
        let arrows = !control.is_text() && control != Control::Invert;
        let value = if focused && arrows && app.editing.is_none() {
            format!("‹ {value} ›")
        } else {
            value
        };
        let width = inner.width as usize;
        let label = format!("{marker} {:<11}", control.label());
        let room = width.saturating_sub(label.chars().count() + 1);
        let value: String = if value.chars().count() > room {
            let tail: String = value.chars().rev().take(room.saturating_sub(1)).collect();
            format!("…{}", tail.chars().rev().collect::<String>())
        } else {
            value
        };
        lines.push(Line::styled(format!("{label} {value:<room$}"), style));
        if matches!(
            control,
            Control::Image | Control::Chars | Control::CellAspect
        ) {
            lines.push(Line::from(""));
        }
    }
    if let Some((tone, text)) = &app.message {
        let color = match tone {
            Tone::Info => Color::Gray,
            Tone::Good => Color::Green,
            Tone::Bad => Color::Red,
        };
        lines.push(Line::from(""));
        lines.push(Line::styled(text.clone(), Style::default().fg(color)));
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(inner, buf);
}

/// The art, centred in its area, cell for cell.
pub struct ArtView<'a> {
    pub canvas: &'a Canvas,
    pub depth: ColorDepth,
}

impl ArtView<'_> {
    fn color(&self, c: Option<Rgb>) -> Option<Color> {
        let c = c?;
        Some(match ansi::index(c, self.depth) {
            Some(i) => Color::Indexed(i),
            None => Color::Rgb(c.0, c.1, c.2),
        })
    }
}

impl Widget for ArtView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (w, h) = (self.canvas.width() as u16, self.canvas.height() as u16);
        let x0 = area.x + area.width.saturating_sub(w) / 2;
        let y0 = area.y + area.height.saturating_sub(h) / 2;
        for (y, row) in self.canvas.rows().enumerate() {
            let y = y0 + y as u16;
            if y >= area.bottom() {
                break;
            }
            for (x, cell) in row.iter().enumerate() {
                let x = x0 + x as u16;
                if x >= area.right() {
                    break;
                }
                let mut style = Style::default();
                if let Some(fg) = self.color(cell.fg) {
                    style = style.fg(fg);
                }
                if let Some(bg) = self.color(cell.bg) {
                    style = style.bg(bg);
                }
                if let Some(target) = buf.cell_mut((x, y)) {
                    let mut tmp = [0u8; 4];
                    target
                        .set_symbol(cell.ch.encode_utf8(&mut tmp))
                        .set_style(style);
                }
            }
        }
    }
}

//! The window, drawn from [`App`]. Layout only: what is valid, and every
//! sentence about the work, comes from the app (and through it, the core).

use dotterel_core::color::{ColorDepth, ColorTarget};
use dotterel_core::style::{Style, DEFAULT_RAMP};
use iced::widget::{column, container, mouse_area, row, scrollable, text, Column, Space};
use iced::{Alignment, Border, Element, Length};
use rime::theme::{self, Palette};
use rime::widgets::{
    button, caption, card, image_view, labeled, section, segmented, select, slider, status_bar,
    stepper, text_field, toggle, Scaling,
};

use crate::app::{
    theme_names, App, DitherChoice, Message, PaletteChoice, StyleChoice, Tone, MAX_COLUMNS,
    MIN_COLUMNS,
};
use crate::native;

/// Width of the controls column.
const SIDEBAR: f32 = 330.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.palette();
    // Every rime component below reads its colours from this scope.
    let _scope = theme::enter(p);
    let _chrome = theme::enter_chrome(app.chrome());

    let mut header = row![].spacing(12).align_y(Alignment::Center);
    if app.unified_title_bar {
        // The traffic lights float over the header's left end.
        header = header.push(Space::new().width(native::TRAFFIC_LIGHTS));
    }
    if let Some(mark) = crate::icon::mark() {
        header = header.push(
            iced::widget::image(mark)
                .width(crate::icon::MARK)
                .height(crate::icon::MARK),
        );
    }
    let header = header
        .push(text("dotterel").size(22).color(p.ink))
        .push(text("image to text art").size(13).color(p.muted))
        .push(Space::new().width(Length::Fill))
        .push(select(theme_names(), Some(app.theme_name), Message::Theme));
    let header: Element<'_, Message> = if app.unified_title_bar {
        mouse_area(container(header).padding([10, 16]))
            .on_press(Message::DragWindow)
            .into()
    } else {
        container(header).padding([10, 16]).into()
    };

    let controls = scrollable(sidebar(app, p).padding([4, 16]).width(SIDEBAR))
        .height(Length::Fill)
        .width(SIDEBAR + 12.0);
    let body = row![controls, preview(app, p)]
        .spacing(8)
        .height(Length::Fill);

    let status = status_bar(
        &app.input_name().unwrap_or_else(|| "No image".into()),
        &app.status(),
    );
    let page = column![
        header,
        container(body).padding([0, 16]).height(Length::Fill),
        status
    ];
    let translucent = app.translucent();
    container(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: (!translucent).then(|| p.bg.into()),
            ..container::Style::default()
        })
        .into()
}

fn sidebar(app: &App, p: Palette) -> Column<'_, Message> {
    let s = &app.settings;
    let mut col = column![].spacing(14);

    col = col.push(section("Image")).push(
        row![
            text(app.input_name().unwrap_or_else(|| "None yet".into()))
                .size(13)
                .color(p.muted)
                .width(Length::Fill),
            button::bordered("Open…", Message::Open),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    col = col
        .push(section("Drawing"))
        .push(labeled(
            "Style",
            select(
                StyleChoice::all(),
                Some(StyleChoice(s.style)),
                Message::Style,
            )
            .width(Length::Fill),
        ))
        .push(text(s.style.description()).size(12).color(p.muted))
        .push(slider(
            "Columns",
            MIN_COLUMNS as f32..=MAX_COLUMNS as f32,
            s.columns as f32,
            s.columns.to_string(),
            Message::Columns,
        ));
    if s.style.uses_chars() {
        let placeholder = if s.style == Style::Glyph {
            "all of printable ASCII"
        } else {
            DEFAULT_RAMP
        };
        col = col.push(labeled(
            "Characters",
            text_field(placeholder, &s.chars, Message::Chars).id("chars"),
        ));
    }
    if s.style == Style::Edges {
        col = col.push(slider(
            "Edges",
            0.02..=0.5,
            s.edge_threshold,
            format!("{:.2}", s.edge_threshold),
            Message::EdgeThreshold,
        ));
    }
    col = col.push(labeled(
        "Dither",
        select(
            DitherChoice::all(),
            Some(DitherChoice(s.dither)),
            Message::Dither,
        )
        .width(Length::Fill),
    ));

    col = col.push(section("Colour")).push(segmented(
        &[
            ("None", ColorDepth::None),
            ("16", ColorDepth::Ansi16),
            ("256", ColorDepth::Ansi256),
            ("True", ColorDepth::Truecolor),
        ],
        s.color,
        Message::Color,
    ));
    if s.color.is_color() {
        col = col.push(labeled(
            "Palette",
            select(
                PaletteChoice::all(),
                Some(PaletteChoice(s.palette)),
                Message::Palette,
            )
            .width(Length::Fill),
        ));
        if matches!(
            s.style,
            Style::Ramp | Style::Edges | Style::Braille | Style::Glyph
        ) {
            col = col.push(labeled(
                "Paint",
                segmented(
                    &[
                        ("Characters", ColorTarget::Fg),
                        ("Background", ColorTarget::Bg),
                        ("Both", ColorTarget::Both),
                    ],
                    s.target,
                    Message::Target,
                ),
            ));
        }
    }

    let a = &s.adjust;
    col = col
        .push(section("Adjust"))
        .push(slider(
            "Brightness",
            -1.0..=1.0,
            a.brightness,
            format!("{:+.2}", a.brightness),
            Message::Brightness,
        ))
        .push(slider(
            "Contrast",
            0.0..=3.0,
            a.contrast,
            format!("{:.2}", a.contrast),
            Message::Contrast,
        ))
        .push(slider(
            "Gamma",
            0.2..=3.0,
            a.gamma,
            format!("{:.2}", a.gamma),
            Message::Gamma,
        ))
        .push(slider(
            "Saturation",
            0.0..=3.0,
            a.saturation,
            format!("{:.2}", a.saturation),
            Message::Saturation,
        ))
        .push(toggle("Invert (dark on light)", a.invert, Message::Invert))
        .push(button::ghost("Reset adjustments", Message::ResetAdjust));

    let ready = app.preview.is_some();
    col = col
        .push(section("Export"))
        .push(stepper(
            "Font size",
            format!("{} px", s.font_size),
            Message::FontSmaller,
            Message::FontLarger,
        ))
        .push(caption(
            "Save writes the format of the name you give: .png, .txt, .ans, .html or .svg.",
        ))
        .push(
            row![
                button::primary("Save…", Message::Save)
                    .on_press_maybe(ready.then_some(Message::Save)),
                button::secondary("Copy text", Message::CopyText)
                    .on_press_maybe(ready.then_some(Message::CopyText)),
                button::secondary("Copy ANSI", Message::CopyAnsi)
                    .on_press_maybe(ready.then_some(Message::CopyAnsi)),
            ]
            .spacing(8),
        );

    if let Some(f) = &app.feedback {
        let color = match f.tone {
            Tone::Info => p.muted,
            Tone::Good => p.success,
            Tone::Bad => p.danger,
        };
        col = col.push(text(f.text.clone()).size(13).color(color));
    }
    col.push(Space::new().height(12))
}

fn preview(app: &App, p: Palette) -> Element<'_, Message> {
    let inner: Element<'_, Message> = match &app.preview {
        Some(preview) => image_view(&preview.texture, Scaling::Smooth),
        None => {
            let line = if app.loading {
                "Opening…"
            } else if app.rendering {
                "Rendering…"
            } else {
                "Open an image, or drop one on the window."
            };
            column![
                text(line).size(15).color(p.muted),
                button::bordered("Open…", Message::Open),
            ]
            .spacing(12)
            .align_x(Alignment::Center)
            .into()
        }
    };
    let framed = container(inner).center(Length::Fill).padding(12);
    let hover = app.drop_hover;
    let accent = p.accent;
    container(card(framed))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            border: if hover {
                Border {
                    color: accent,
                    width: 2.0,
                    radius: 10.0.into(),
                }
            } else {
                Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

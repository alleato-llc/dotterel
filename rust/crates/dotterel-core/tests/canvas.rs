use dotterel_core::export::text::to_text;
use dotterel_core::{Canvas, Cell, Rgb};

#[test]
fn a_new_canvas_is_blank() {
    let canvas = Canvas::new(3, 2);
    assert_eq!(to_text(&canvas), "   \n   \n");
}

#[test]
fn text_keeps_characters_and_drops_color() {
    let mut canvas = Canvas::new(2, 2);
    canvas.set(0, 0, Cell::plain('#'));
    canvas.set(
        1,
        1,
        Cell {
            ch: '@',
            fg: Some(Rgb(255, 0, 0)),
            bg: None,
        },
    );
    assert_eq!(to_text(&canvas), "# \n @\n");
}

#[test]
fn out_of_range_is_ignored_not_a_panic() {
    let mut canvas = Canvas::new(2, 2);
    canvas.set(5, 5, Cell::plain('x'));
    assert_eq!(canvas.get(2, 0), None);
    assert_eq!(to_text(&canvas), "  \n  \n");
}

#[test]
fn an_empty_canvas_writes_nothing() {
    assert_eq!(to_text(&Canvas::new(0, 0)), "");
}

#[test]
fn hex_round_trips() {
    assert_eq!(Rgb::parse_hex("#1e1E2e"), Some(Rgb(0x1e, 0x1e, 0x2e)));
    assert_eq!(Rgb(1, 2, 255).hex(), "#0102ff");
    assert_eq!(Rgb::parse_hex("#12345"), None);
    assert_eq!(Rgb::parse_hex("zzzzzz"), None);
}

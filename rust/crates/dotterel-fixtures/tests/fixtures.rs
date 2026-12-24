use dotterel_fixtures::{color_bars, gradient, png};

#[test]
fn gradient_runs_black_to_white() {
    let g = gradient(16, 4);
    assert_eq!(g.get_pixel(0, 0).0, [0, 0, 0]);
    assert_eq!(g.get_pixel(15, 3).0, [255, 255, 255]);
}

#[test]
fn bars_start_red_and_end_magenta() {
    let b = color_bars(60, 2);
    assert_eq!(b.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(b.get_pixel(59, 1).0, [255, 0, 255]);
}

#[test]
fn png_round_trips() {
    let g = gradient(8, 8);
    let back = image::load_from_memory(&png(&g)).unwrap().to_rgb8();
    assert_eq!(back, g);
}

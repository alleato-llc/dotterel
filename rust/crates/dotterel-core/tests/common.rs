// Shared helpers for the core's tests (included with `mod common;`).
#![allow(dead_code)]

use dotterel_core::load::{self, Image};
use dotterel_core::render::RenderOptions;
use dotterel_core::{render, Canvas};

pub fn image(rgb: &image::RgbImage) -> Image {
    load::decode(&dotterel_fixtures::png(rgb)).expect("fixture decodes")
}

pub fn draw(img: &Image, o: &RenderOptions) -> Canvas {
    render::render(img, o).expect("renders")
}

pub fn chars(c: &Canvas) -> String {
    dotterel_core::export::text::to_text(c)
}

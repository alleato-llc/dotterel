//! Anything that parses input it did not write must not panic.

use dotterel_core::files::RenderForm;
use dotterel_core::raster::Raster;
use dotterel_core::terminal::Terminal;
use proptest::prelude::*;

proptest! {
    #[test]
    fn decoding_arbitrary_bytes_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = dotterel_core::load::decode(&bytes);
    }

    #[test]
    fn decoding_a_mangled_png_never_panics(flips in proptest::collection::vec((0usize..400, any::<u8>()), 1..8)) {
        let mut png = dotterel_fixtures::png(&dotterel_fixtures::color_bars(24, 12));
        for (i, b) in flips {
            let i = i % png.len();
            png[i] ^= b;
        }
        let _ = dotterel_core::load::decode(&png);
    }

    #[test]
    fn any_chars_are_accepted_or_refused_cleanly(chars in ".{0,12}") {
        for style in dotterel_core::style::Style::ALL {
            let _ = RenderForm {
                input: Some("x.png".into()),
                chars: Some(chars.clone()),
                style,
                ..RenderForm::default()
            }
            .plan(&Terminal::default());
        }
    }

    #[test]
    fn resampling_keeps_the_mean(w in 1usize..40, h in 1usize..40, nw in 1usize..40, nh in 1usize..40, v in 0.0f32..1.0) {
        let r = Raster::new(w, h, vec![[v, v, v, 1.0]; w * h]);
        let out = r.resample(nw, nh);
        for p in out.pixels() {
            prop_assert!((p[0] - v).abs() < 1e-4, "{p:?}");
            prop_assert!((p[3] - 1.0).abs() < 1e-4);
        }
    }
}

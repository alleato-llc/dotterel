use dotterel_core::grid::{resolve, Size, MAX_SIDE};
use dotterel_core::Error;

#[test]
fn width_keeps_the_shape_with_tall_cells() {
    // A square image in cells half as wide as tall: half as many rows.
    assert_eq!(resolve(100, 100, Size::Width(40), 0.5).unwrap(), (40, 20));
    assert_eq!(resolve(100, 100, Size::Height(20), 0.5).unwrap(), (40, 20));
}

#[test]
fn fit_stays_inside_the_box() {
    // Wide image: limited by columns.
    assert_eq!(
        resolve(
            400,
            100,
            Size::Fit {
                columns: 80,
                rows: 50
            },
            0.5
        )
        .unwrap(),
        (80, 10)
    );
    // Tall image: limited by rows.
    let (c, r) = resolve(
        100,
        400,
        Size::Fit {
            columns: 80,
            rows: 20,
        },
        0.5,
    )
    .unwrap();
    assert_eq!(r, 20);
    assert!(c <= 80);
}

#[test]
fn exact_is_exact_and_tiny_is_at_least_one() {
    assert_eq!(
        resolve(
            10,
            1000,
            Size::Exact {
                columns: 3,
                rows: 7
            },
            0.5
        )
        .unwrap(),
        (3, 7)
    );
    assert_eq!(resolve(1000, 1, Size::Width(10), 0.5).unwrap(), (10, 1));
}

#[test]
fn zero_and_huge_are_refused() {
    assert!(matches!(
        resolve(10, 10, Size::Width(0), 0.5),
        Err(Error::ZeroSize(_))
    ));
    assert!(matches!(
        resolve(10, 10, Size::Width(MAX_SIDE + 1), 0.5),
        Err(Error::GridTooLarge { .. })
    ));
    assert!(matches!(
        resolve(
            10,
            10,
            Size::Exact {
                columns: 1500,
                rows: 1500
            },
            0.5
        ),
        Err(Error::GridTooLarge { .. })
    ));
}

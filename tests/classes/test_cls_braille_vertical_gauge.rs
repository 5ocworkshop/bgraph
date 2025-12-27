// <FILE>tests/classes/test_cls_braille_vertical_gauge.rs</FILE> - <DESC>Tests for BrailleVerticalGauge widget</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added high-resolution 8x rendering tests</CLOG>

use bgraph::{BrailleVerticalGauge, ColorGradient};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

// Braille fill patterns for verification
const BRAILLE_EMPTY: char = '\u{2800}'; // ⠀
const BRAILLE_1ROW: char = '\u{28C0}'; // ⣀
const BRAILLE_2ROW: char = '\u{28E4}'; // ⣤
const BRAILLE_3ROW: char = '\u{28F6}'; // ⣶
const BRAILLE_FULL: char = '\u{28FF}'; // ⣿
const BRAILLE_8X_3: char = '\u{28E0}'; // ⣠ (3/8)

#[test]
fn test_new_creates_gauge_with_value() {
    let gauge = BrailleVerticalGauge::new(50);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    // 4 cells * 4 sub-levels = 16 total, 50% = 8 sub-levels = 2 full cells
    // Bottom 2 cells should be full, top 2 empty
}

#[test]
fn test_zero_value_shows_all_empty() {
    let gauge = BrailleVerticalGauge::new(0);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..4 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.symbol(), BRAILLE_EMPTY.to_string());
    }
}

#[test]
fn test_100_value_shows_all_full() {
    let gauge = BrailleVerticalGauge::new(100);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..4 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.symbol(), BRAILLE_FULL.to_string());
    }
}

#[test]
fn test_clamps_value_above_100() {
    let gauge = BrailleVerticalGauge::new(150);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Should be clamped to 100%, all full
    for y in 0..4 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.symbol(), BRAILLE_FULL.to_string());
    }
}

#[test]
fn test_25_percent_shows_one_row() {
    // With 4 cells * 4 sub-levels = 16 total
    // 25% = 4 sub-levels = 1 full cell at bottom
    let gauge = BrailleVerticalGauge::new(25);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // y=3 (bottom) should be full
    assert_eq!(buf.cell((0, 3)).unwrap().symbol(), BRAILLE_FULL.to_string());
    // y=0,1,2 should be empty
    for y in 0..3 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(
            cell.symbol(),
            BRAILLE_EMPTY.to_string(),
            "Row {} should be empty",
            y
        );
    }
}

#[test]
fn test_partial_cell_fill() {
    // With 1 cell, 4 sub-levels total
    // 50% = 2 sub-levels filled
    let gauge = BrailleVerticalGauge::new(50);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Should show 2-row braille pattern
    assert_eq!(buf.cell((0, 0)).unwrap().symbol(), BRAILLE_2ROW.to_string());
}

#[test]
fn test_partial_cell_fill_25_percent() {
    // With 1 cell, 4 sub-levels total
    // 25% = 1 sub-level filled
    let gauge = BrailleVerticalGauge::new(25);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    assert_eq!(buf.cell((0, 0)).unwrap().symbol(), BRAILLE_1ROW.to_string());
}

#[test]
fn test_partial_cell_fill_75_percent() {
    // With 1 cell, 4 sub-levels total
    // 75% = 3 sub-levels filled
    let gauge = BrailleVerticalGauge::new(75);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    assert_eq!(buf.cell((0, 0)).unwrap().symbol(), BRAILLE_3ROW.to_string());
}

#[test]
fn test_gradient_applies_colors() {
    let gradient = ColorGradient::two_point(Color::Rgb(50, 50, 50), Color::Rgb(255, 255, 255));
    let gauge = BrailleVerticalGauge::new(100).gradient(gradient);
    let area = Rect::new(0, 0, 1, 4);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Bottom (y=3) should be darker than top (y=0)
    let bottom_cell = buf.cell((0, 3)).unwrap();
    let top_cell = buf.cell((0, 0)).unwrap();

    let (bottom_r, _, _) = match bottom_cell.fg {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => panic!("Expected RGB color at bottom"),
    };
    let (top_r, _, _) = match top_cell.fg {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => panic!("Expected RGB color at top"),
    };

    assert!(top_r > bottom_r, "Top should be brighter than bottom");
}

#[test]
fn test_style_applies_when_no_gradient() {
    let gauge = BrailleVerticalGauge::new(100).style(Style::default().fg(Color::Magenta));
    let area = Rect::new(0, 0, 1, 2);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..2 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Magenta);
    }
}

#[test]
fn test_background_style_applies_to_unfilled() {
    let gauge = BrailleVerticalGauge::new(0).background_style(Style::default().fg(Color::Red));
    let area = Rect::new(0, 0, 1, 2);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..2 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Red);
    }
}

#[test]
fn test_renders_across_width() {
    let gauge = BrailleVerticalGauge::new(100);
    let area = Rect::new(0, 0, 3, 2);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..2 {
        for x in 0..3 {
            let cell = buf.cell((x, y)).unwrap();
            assert_eq!(cell.symbol(), BRAILLE_FULL.to_string());
        }
    }
}

#[test]
fn test_empty_area_does_not_panic() {
    let gauge = BrailleVerticalGauge::new(50);

    // Zero width
    let area = Rect::new(0, 0, 0, 4);
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
    gauge.clone().render(area, &mut buf);

    // Zero height
    let area = Rect::new(0, 0, 4, 0);
    gauge.render(area, &mut buf);
    // No panic = success
}

#[test]
fn test_4x_resolution_granularity() {
    // With 2 cells = 8 sub-levels
    // Test granularity: filled = 8 * value / 100 (integer division)
    let area = Rect::new(0, 0, 1, 2);

    // 13% = 8*13/100 = 1 sub-level = bottom cell shows 1 row
    let gauge = BrailleVerticalGauge::new(13);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    assert_eq!(buf.cell((0, 1)).unwrap().symbol(), BRAILLE_1ROW.to_string());
    assert_eq!(
        buf.cell((0, 0)).unwrap().symbol(),
        BRAILLE_EMPTY.to_string()
    );

    // 38% = 8*38/100 = 3 sub-levels = bottom cell 3 rows
    let gauge = BrailleVerticalGauge::new(38);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    assert_eq!(buf.cell((0, 1)).unwrap().symbol(), BRAILLE_3ROW.to_string());
    assert_eq!(
        buf.cell((0, 0)).unwrap().symbol(),
        BRAILLE_EMPTY.to_string()
    );
}

#[test]
fn test_high_resolution_single_cell_uses_8x_patterns() {
    // With 1 cell and 8 sub-levels, 38% -> 3/8 = ⣠ (not 4x 2-row ⣤)
    let gauge = BrailleVerticalGauge::new(38).high_resolution(true);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    let cell = buf.cell((0, 0)).unwrap();
    assert_eq!(cell.symbol(), BRAILLE_8X_3.to_string());
}

#[test]
fn test_high_resolution_horizontal_spread() {
    // With width >= 2, high-res spreads sub-levels across cells
    let gauge = BrailleVerticalGauge::new(38).high_resolution(true);
    let area = Rect::new(0, 0, 2, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    let left = buf.cell((0, 0)).unwrap().symbol();
    let right = buf.cell((1, 0)).unwrap().symbol();

    assert_eq!(left, BRAILLE_1ROW.to_string());
    assert_eq!(right, BRAILLE_2ROW.to_string());
}

// <FILE>tests/classes/test_cls_braille_vertical_gauge.rs</FILE> - <DESC>Tests for BrailleVerticalGauge widget</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

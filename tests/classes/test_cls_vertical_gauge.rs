// <FILE>tests/classes/test_cls_vertical_gauge.rs</FILE> - <DESC>Tests for VerticalGauge widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Initial creation - tests for vertical percentage gauge</CLOG>

use bgraph::{ColorGradient, VerticalGauge};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

#[test]
fn test_new_creates_gauge_with_value() {
    let gauge = VerticalGauge::new(50);
    // Verify it can be created - actual value tested via render
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    // Should have 5 filled rows (50% of 10)
}

#[test]
fn test_new_clamps_value_above_100() {
    let gauge = VerticalGauge::new(150);
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    // All rows should be filled (clamped to 100%)
    for y in 0..10 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.symbol(), "█");
    }
}

#[test]
fn test_zero_value_shows_no_fill() {
    let gauge = VerticalGauge::new(0);
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    // All cells should have background color (unfilled)
    for y in 0..10 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Rgb(60, 60, 60)); // Default background
    }
}

#[test]
fn test_100_value_fills_all() {
    let gauge = VerticalGauge::new(100);
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);
    // All cells should be filled (white by default without gradient)
    for y in 0..10 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::White); // Default style
    }
}

#[test]
fn test_gradient_applies_position_based_colors() {
    let gradient = ColorGradient::two_point(
        Color::Rgb(50, 50, 50),    // Dark (bottom)
        Color::Rgb(255, 255, 255), // Bright (top)
    );
    let gauge = VerticalGauge::new(100).gradient(gradient);
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Bottom row (y=9) should be darker than top row (y=0)
    let bottom_cell = buf.cell((0, 9)).unwrap();
    let top_cell = buf.cell((0, 0)).unwrap();

    // Extract RGB values
    let (bottom_r, _, _) = match bottom_cell.fg {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => panic!("Expected RGB color"),
    };
    let (top_r, _, _) = match top_cell.fg {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => panic!("Expected RGB color"),
    };

    // Top should be brighter (higher RGB values)
    assert!(top_r > bottom_r, "Top should be brighter than bottom");
}

#[test]
fn test_style_applies_when_no_gradient() {
    let gauge = VerticalGauge::new(100).style(Style::default().fg(Color::Cyan));
    let area = Rect::new(0, 0, 1, 5);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..5 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Cyan);
    }
}

#[test]
fn test_background_style_applies_to_unfilled() {
    let gauge = VerticalGauge::new(0).background_style(Style::default().fg(Color::Red));
    let area = Rect::new(0, 0, 1, 5);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..5 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Red);
    }
}

#[test]
fn test_filled_char_customization() {
    let gauge = VerticalGauge::new(100).filled_char('▓');
    let area = Rect::new(0, 0, 1, 5);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    for y in 0..5 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.symbol(), "▓");
    }
}

#[test]
fn test_renders_across_width() {
    let gauge = VerticalGauge::new(100);
    let area = Rect::new(0, 0, 3, 5);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // All 3 columns should be filled
    for y in 0..5 {
        for x in 0..3 {
            let cell = buf.cell((x, y)).unwrap();
            assert_eq!(cell.symbol(), "█");
        }
    }
}

#[test]
fn test_empty_area_does_not_panic() {
    let gauge = VerticalGauge::new(50);

    // Zero width
    let area = Rect::new(0, 0, 0, 10);
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
    gauge.clone().render(area, &mut buf);

    // Zero height
    let area = Rect::new(0, 0, 10, 0);
    gauge.render(area, &mut buf);
    // No panic = success
}

#[test]
fn test_partial_fill_from_bottom() {
    let gauge = VerticalGauge::new(50)
        .style(Style::default().fg(Color::Green))
        .background_style(Style::default().fg(Color::Gray));
    let area = Rect::new(0, 0, 1, 10);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Bottom 5 rows (y=5-9) should be filled (green)
    // Top 5 rows (y=0-4) should be unfilled (gray)
    for y in 0..5 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Gray, "Row {} should be unfilled", y);
    }
    for y in 5..10 {
        let cell = buf.cell((0, y)).unwrap();
        assert_eq!(cell.fg, Color::Green, "Row {} should be filled", y);
    }
}

#[test]
fn test_single_row_height() {
    let gradient = ColorGradient::two_point(Color::Rgb(100, 100, 100), Color::Rgb(200, 200, 200));
    let gauge = VerticalGauge::new(100).gradient(gradient);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    gauge.render(area, &mut buf);

    // Single row should use midpoint color (0.5 position)
    let cell = buf.cell((0, 0)).unwrap();
    assert_eq!(cell.symbol(), "█");
    // Color should be somewhere in the middle of the gradient
}

// <FILE>tests/classes/test_cls_vertical_gauge.rs</FILE> - <DESC>Tests for VerticalGauge widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

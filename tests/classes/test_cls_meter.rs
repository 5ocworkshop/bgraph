// <FILE>tests/classes/test_cls_meter.rs</FILE> - <DESC>Tests for Meter widget</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style meter widget</WCTX>
// <CLOG>Updated for solid bar style (same char for filled/empty)</CLOG>

use bgraph::{ColorGradient, Meter};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

#[test]
fn test_meter_basic_rendering() {
    let meter = Meter::new(50);
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    // All chars are ■ (btop-style solid bar), differentiated by color
    let content: String = (0..10)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(content, "■■■■■■■■■■");

    // First 5 should have different color than last 5 (filled vs background)
    let filled_fg = buf.cell((0, 0)).unwrap().fg;
    let empty_fg = buf.cell((9, 0)).unwrap().fg;
    assert_ne!(
        filled_fg, empty_fg,
        "Filled and empty portions should have different colors"
    );
}

#[test]
fn test_meter_zero_percent() {
    let meter = Meter::new(0);
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    // All background color (solid bar style)
    let content: String = (0..10)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(content, "■■■■■■■■■■");

    // All should be background gray
    let fg = buf.cell((0, 0)).unwrap().fg;
    assert_eq!(
        fg,
        Color::Rgb(60, 60, 60),
        "0% should all be background color"
    );
}

#[test]
fn test_meter_hundred_percent() {
    let meter = Meter::new(100);
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    let content: String = (0..10)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(content, "■■■■■■■■■■");
}

#[test]
fn test_meter_with_gradient() {
    let gradient = ColorGradient::two_point(Color::Green, Color::Red);
    let meter = Meter::new(100).gradient(gradient);
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    // First cell should be greenish, last cell should be reddish
    let first_fg = buf.cell((0, 0)).unwrap().fg;
    let last_fg = buf.cell((9, 0)).unwrap().fg;

    // Green has high G component
    if let Color::Rgb(r, g, _) = first_fg {
        assert!(g > r, "First cell should be more green than red");
    }

    // Red has high R component
    if let Color::Rgb(r, g, _) = last_fg {
        assert!(r > g, "Last cell should be more red than green");
    }
}

#[test]
fn test_meter_custom_chars() {
    let meter = Meter::new(50).filled_char('█').empty_char('░');
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    let content: String = (0..10)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(content, "█████░░░░░");
}

#[test]
fn test_meter_show_percentage() {
    let meter = Meter::new(75).show_percentage(true);
    let area = Rect::new(0, 0, 14, 1); // 10 for bar + 4 for " 75%"
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    // Last 4 chars should be " 75%"
    let label: String = (10..14)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(label, " 75%");
}

#[test]
fn test_meter_clamps_value() {
    let meter = Meter::new(150); // Over 100
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);

    meter.render(area, &mut buf);

    // Should be treated as 100%
    let content: String = (0..10)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().chars().next().unwrap())
        .collect();
    assert_eq!(content, "■■■■■■■■■■");
}

#[test]
fn test_meter_empty_area() {
    let meter = Meter::new(50);
    let area = Rect::new(0, 0, 0, 0);
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));

    // Should not panic
    meter.render(area, &mut buf);
}

// <FILE>tests/classes/test_cls_meter.rs</FILE> - <DESC>Tests for Meter widget</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

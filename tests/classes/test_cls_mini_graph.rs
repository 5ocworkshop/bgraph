// <FILE>tests/classes/test_cls_mini_graph.rs</FILE> - <DESC>Tests for MiniGraph widget</DESC>
// <VERS>VERSION: 1.2.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added high-resolution rendering test</CLOG>

use bgraph::{ColorGradient, MiniGraph};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

#[test]
fn test_mini_graph_basic_rendering() {
    let data = [0.0, 25.0, 50.0, 75.0, 100.0];
    let mini = MiniGraph::new(&data).y_range(0.0, 100.0);

    let area = Rect::new(0, 0, 5, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // Should render braille characters
    for x in 0..5 {
        let symbol = buf.cell((x, 0)).unwrap().symbol();
        assert!(!symbol.is_empty(), "Cell {} should have a symbol", x);
    }
}

#[test]
fn test_mini_graph_all_zero() {
    let data = [0.0, 0.0, 0.0, 0.0];
    let mini = MiniGraph::new(&data).y_range(0.0, 100.0);

    let area = Rect::new(0, 0, 4, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // All zero values should produce space characters (braille level 0→0)
    for x in 0..4 {
        let symbol = buf.cell((x, 0)).unwrap().symbol();
        assert_eq!(symbol, " ", "Zero values should render as space");
    }
}

#[test]
fn test_mini_graph_all_max() {
    let data = [100.0, 100.0, 100.0, 100.0];
    let mini = MiniGraph::new(&data).y_range(0.0, 100.0);

    let area = Rect::new(0, 0, 4, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // All max values should produce full braille (level 4→4 = ⣿)
    for x in 0..4 {
        let symbol = buf.cell((x, 0)).unwrap().symbol();
        assert_eq!(symbol, "⣿", "Max values should render as full braille");
    }
}

#[test]
fn test_mini_graph_with_gradient() {
    let data = [0.0, 50.0, 100.0];
    let gradient = ColorGradient::two_point(Color::Blue, Color::Red);
    let mini = MiniGraph::new(&data).y_range(0.0, 100.0).gradient(gradient);

    let area = Rect::new(0, 0, 3, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // Colors should vary based on max(prev, curr)
    let last_fg = buf.cell((2, 0)).unwrap().fg;

    // First cell (0→50) should be mid-ish, last cell (50→100) should be reddish
    if let Color::Rgb(r, _, b) = last_fg {
        assert!(r > b, "Last cell should be more red than blue");
    }
}

#[test]
fn test_mini_graph_custom_range() {
    let data = [50.0, 75.0, 100.0]; // Min is 50, max is 100
    let mini = MiniGraph::new(&data).y_range(50.0, 100.0);

    let area = Rect::new(0, 0, 3, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // With range 50-100, value 50 = 0%, 100 = 100%
    // First cell should be low level, last should be high
    let first = buf.cell((0, 0)).unwrap().symbol();
    let last = buf.cell((2, 0)).unwrap().symbol();

    assert_ne!(
        first, last,
        "Different values should produce different symbols"
    );
}

#[test]
fn test_mini_graph_empty_data() {
    let data: [f32; 0] = [];
    let mini = MiniGraph::new(&data);

    let area = Rect::new(0, 0, 5, 1);
    let mut buf = Buffer::empty(area);

    // Should not panic with empty data
    mini.render(area, &mut buf);
}

#[test]
fn test_mini_graph_single_value() {
    let data = [50.0];
    let mini = MiniGraph::new(&data).y_range(0.0, 100.0);

    let area = Rect::new(0, 0, 3, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // Should render the same value across all cells
    let symbol = buf.cell((0, 0)).unwrap().symbol();
    assert!(!symbol.is_empty());
}

#[test]
fn test_mini_graph_empty_area() {
    let data = [50.0, 75.0];
    let mini = MiniGraph::new(&data);

    let area = Rect::new(0, 0, 0, 0);
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));

    // Should not panic with empty area
    mini.render(area, &mut buf);
}

#[test]
fn test_mini_graph_zero_range_gradient() {
    let data = [10.0, 10.0];
    let gradient = ColorGradient::two_point(Color::Blue, Color::Red);
    let mini = MiniGraph::new(&data).y_range(10.0, 10.0).gradient(gradient);

    let area = Rect::new(0, 0, 2, 1);
    let mut buf = Buffer::empty(area);

    // Should not panic with zero range
    mini.render(area, &mut buf);
}

#[test]
fn test_mini_graph_high_resolution_single_cell() {
    let data = [50.0];
    let mini = MiniGraph::new(&data)
        .y_range(0.0, 100.0)
        .high_resolution(true);

    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);

    mini.render(area, &mut buf);

    // 50% -> level 4/8 = ⣤
    let symbol = buf.cell((0, 0)).unwrap().symbol();
    assert_eq!(symbol, "⣤");
}

// <FILE>tests/classes/test_cls_mini_graph.rs</FILE> - <DESC>Tests for MiniGraph widget</DESC>
// <VERS>END OF VERSION: 1.2.0</VERS>

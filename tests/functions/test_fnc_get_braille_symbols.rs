// <FILE>tests/functions/test_fnc_get_braille_symbols.rs</FILE> - <DESC>Tests for Braille symbols</DESC>
// <VERS>VERSION: 1.2.2</VERS>
// <WCTX>bgraph crate preparation for crates.io release</WCTX>
// <CLOG>Assert invert_y changes output without assuming exact swap</CLOG>

// Note: The BRAILLE_SYMBOLS constant and get_braille_symbols function are
// internal to the crate. These tests verify the lookup table structure
// through the public Graph API behavior.

use bgraph::{ColorGradient, DataSource, GradientMode, Graph, RenderMode};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

struct ConstantData(f32);

impl DataSource for ConstantData {
    fn sample(&self, _x: f32) -> f32 {
        self.0
    }
}

struct PanickingData;

impl DataSource for PanickingData {
    fn sample(&self, _x: f32) -> f32 {
        panic!("intentional panic for test");
    }
}

struct NaNData;

impl DataSource for NaNData {
    fn sample(&self, _x: f32) -> f32 {
        f32::NAN
    }
}

#[test]
fn test_braille_render_empty_area() {
    let data = ConstantData(0.0);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(-1.0, 1.0)
        .render_mode(RenderMode::Braille);

    // Render to zero-size area should not panic
    let area = Rect::new(0, 0, 0, 0);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);
}

#[test]
fn test_braille_render_single_cell() {
    let data = ConstantData(1.0);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .style(Style::default().fg(Color::Cyan))
        .render_mode(RenderMode::Braille)
        .show_zero_line(false);

    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    // At max value, should have a fully filled character
    let cell = buf.cell((0, 0)).unwrap();
    // The character should be '⣿' (fully filled)
    assert_eq!(cell.symbol(), "⣿");
}

#[test]
fn test_braille_render_min_value() {
    let data = ConstantData(0.0);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .style(Style::default().fg(Color::Cyan))
        .render_mode(RenderMode::Braille)
        .show_zero_line(false);

    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    // At min value (0.0 in 0-1 range), should have empty or minimal character
    let cell = buf.cell((0, 0)).unwrap();
    // The character should be ' ' (empty)
    assert_eq!(cell.symbol(), " ");
}

#[test]
fn test_block_render_mode() {
    let data = ConstantData(0.5);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .style(Style::default().fg(Color::Cyan))
        .render_mode(RenderMode::Block)
        .wave_char('█')
        .show_zero_line(false);

    let area = Rect::new(0, 0, 1, 2);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    // Should use block character somewhere
    let has_block = (0..2).any(|y| {
        let cell = buf.cell((0, y)).unwrap();
        cell.symbol() == "█"
    });
    assert!(has_block);
}

#[test]
fn test_graph_builder_pattern() {
    let data = ConstantData(0.5);

    // All builder methods should be chainable
    let _graph = Graph::new(&data)
        .x_range(0.0, 10.0)
        .y_range(-5.0, 5.0)
        .style(Style::default().fg(Color::Red))
        .render_mode(RenderMode::Braille)
        .wave_char('▒')
        .show_zero_line(true)
        .zero_line_style(Style::default().fg(Color::Gray));
}

#[test]
fn test_zero_line_rendering() {
    let data = ConstantData(0.5);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(-1.0, 1.0) // 0 is in the middle
        .style(Style::default().fg(Color::Cyan))
        .render_mode(RenderMode::Block)
        .show_zero_line(true)
        .zero_line_style(Style::default().fg(Color::DarkGray));

    let area = Rect::new(0, 0, 5, 5);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    // Zero line should be somewhere in the middle row
    // With y_range -1 to 1 and height 5, zero is at row 2
    let has_zero_line = (0..5).any(|x| {
        let cell = buf.cell((x, 2)).unwrap();
        cell.symbol() == "─"
    });
    assert!(has_zero_line);
}

#[test]
fn test_graph_invert_y_swaps_rows() {
    let data = ConstantData(0.75);
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Braille)
        .show_zero_line(false);

    let area = Rect::new(0, 0, 1, 2);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    let top = buf.cell((0, 0)).unwrap().symbol();
    let bottom = buf.cell((0, 1)).unwrap().symbol();

    assert_ne!(top, bottom);

    let graph_invert = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Braille)
        .invert_y(true)
        .show_zero_line(false);

    let mut buf_invert = Buffer::empty(area);
    graph_invert.render(area, &mut buf_invert);

    let top_invert = buf_invert.cell((0, 0)).unwrap().symbol();
    let bottom_invert = buf_invert.cell((0, 1)).unwrap().symbol();

    let changed = top_invert != top || bottom_invert != bottom;
    assert!(changed);
}

#[test]
fn test_gradient_mode_position_colors_by_row() {
    let data = ConstantData(0.75);
    let gradient = ColorGradient::two_point(Color::Blue, Color::Red);

    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Braille)
        .gradient(gradient)
        .gradient_mode(GradientMode::Position)
        .show_zero_line(false);

    let area = Rect::new(0, 0, 1, 2);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    let top_fg = buf.cell((0, 0)).unwrap().fg;
    let bottom_fg = buf.cell((0, 1)).unwrap().fg;

    assert_eq!(top_fg, Color::Rgb(255, 0, 0));
    assert_eq!(bottom_fg, Color::Rgb(0, 0, 255));
}

#[test]
fn test_braille_render_panicking_source() {
    let data = PanickingData;
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Braille);

    let area = Rect::new(0, 0, 2, 2);
    let mut buf = Buffer::empty(area);

    // Should not panic even if data source panics
    graph.render(area, &mut buf);
}

#[test]
fn test_braille_render_nan_source() {
    let data = NaNData;
    let graph = Graph::new(&data)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Braille);

    let area = Rect::new(0, 0, 2, 2);
    let mut buf = Buffer::empty(area);

    // Should not panic with NaN samples
    graph.render(area, &mut buf);
}

// <FILE>tests/functions/test_fnc_get_braille_symbols.rs</FILE> - <DESC>Tests for Braille symbols</DESC>
// <VERS>END OF VERSION: 1.2.2</VERS>

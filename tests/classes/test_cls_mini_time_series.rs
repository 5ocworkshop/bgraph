// <FILE>tests/classes/test_cls_mini_time_series.rs</FILE> - <DESC>Tests for MiniTimeSeries widget</DESC>
// <VERS>VERSION: 1.2.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added high-resolution rendering test</CLOG>

use bgraph::{ColorGradient, MiniTimeSeries, MiniTimeSeriesState};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::StatefulWidget;

#[test]
fn test_mini_time_series_basic_rendering() {
    let mut state = MiniTimeSeriesState::with_range(10, 0.0, 100.0);
    state.push(0.0);
    state.push(25.0);
    state.push(50.0);
    state.push(75.0);
    state.push(100.0);

    let widget = MiniTimeSeries::new();
    let area = Rect::new(0, 0, 5, 1);
    let mut buf = Buffer::empty(area);

    widget.render(area, &mut buf, &mut state);

    // Should render braille characters
    for x in 0..5 {
        let symbol = buf.cell((x, 0)).unwrap().symbol();
        assert!(!symbol.is_empty(), "Cell {} should have a symbol", x);
    }
}

#[test]
fn test_mini_time_series_empty_state() {
    let mut state = MiniTimeSeriesState::new(10);
    let widget = MiniTimeSeries::new();

    let area = Rect::new(0, 0, 5, 1);
    let mut buf = Buffer::empty(area);

    // Should not panic with empty state
    widget.render(area, &mut buf, &mut state);
}

#[test]
fn test_mini_time_series_state_push() {
    let mut state = MiniTimeSeriesState::with_range(5, 0.0, 100.0);

    assert_eq!(state.len(), 0);

    state.push(10.0);
    assert_eq!(state.len(), 1);

    state.push(20.0);
    assert_eq!(state.len(), 2);

    // Fill to capacity
    state.push(30.0);
    state.push(40.0);
    state.push(50.0);
    assert_eq!(state.len(), 5);

    // Push beyond capacity - oldest should be dropped
    state.push(60.0);
    assert_eq!(state.len(), 5);
}

#[test]
fn test_mini_time_series_with_gradient() {
    let mut state = MiniTimeSeriesState::with_range(5, 0.0, 100.0);
    state.push(0.0);
    state.push(50.0);
    state.push(100.0);

    let gradient = ColorGradient::two_point(Color::Blue, Color::Red);
    let widget = MiniTimeSeries::new().gradient(gradient);

    let area = Rect::new(0, 0, 3, 1);
    let mut buf = Buffer::empty(area);

    widget.render(area, &mut buf, &mut state);

    // Last cell should be reddish (100% value)
    let last_fg = buf.cell((2, 0)).unwrap().fg;
    if let Color::Rgb(r, _, b) = last_fg {
        assert!(r > b, "Last cell should be more red than blue");
    }
}

#[test]
fn test_mini_time_series_state_y_range() {
    let mut state = MiniTimeSeriesState::new(10);
    assert_eq!(state.y_range(), (0.0, 100.0)); // Default

    state.set_y_range(50.0, 150.0);
    assert_eq!(state.y_range(), (50.0, 150.0));
}

#[test]
fn test_mini_time_series_ring_buffer_behavior() {
    let mut state = MiniTimeSeriesState::with_range(3, 0.0, 100.0);

    // Fill buffer
    state.push(10.0);
    state.push(20.0);
    state.push(30.0);

    // Overflow - oldest (10.0) should be dropped
    state.push(40.0);

    let data: Vec<f32> = state.iter().copied().collect();
    assert_eq!(data, vec![20.0, 30.0, 40.0]);
}

#[test]
fn test_mini_time_series_capacity() {
    let state = MiniTimeSeriesState::new(100);
    assert_eq!(state.capacity(), 100);

    let state2 = MiniTimeSeriesState::with_range(50, 0.0, 100.0);
    assert_eq!(state2.capacity(), 50);
}

#[test]
fn test_mini_time_series_empty_area() {
    let mut state = MiniTimeSeriesState::with_range(10, 0.0, 100.0);
    state.push(50.0);

    let widget = MiniTimeSeries::new();
    let area = Rect::new(0, 0, 0, 0);
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));

    // Should not panic
    widget.render(area, &mut buf, &mut state);
}

#[test]
fn test_mini_time_series_iter() {
    let mut state = MiniTimeSeriesState::with_range(5, 0.0, 100.0);
    state.push(1.0);
    state.push(2.0);
    state.push(3.0);

    let values: Vec<f32> = state.iter().copied().collect();
    assert_eq!(values, vec![1.0, 2.0, 3.0]);
}

#[test]
fn test_mini_time_series_state_capacity_zero() {
    let mut state = MiniTimeSeriesState::new(0);
    state.push(1.0);
    assert_eq!(state.len(), 0);
    assert!(state.is_empty());
}

#[test]
fn test_mini_time_series_high_resolution_single_cell() {
    let mut state = MiniTimeSeriesState::with_range(1, 0.0, 100.0);
    state.push(50.0);

    let widget = MiniTimeSeries::new().high_resolution(true);
    let area = Rect::new(0, 0, 1, 1);
    let mut buf = Buffer::empty(area);

    widget.render(area, &mut buf, &mut state);

    // 50% -> level 4/8 = ⣤
    let symbol = buf.cell((0, 0)).unwrap().symbol();
    assert_eq!(symbol, "⣤");
}

// <FILE>tests/classes/test_cls_mini_time_series.rs</FILE> - <DESC>Tests for MiniTimeSeries widget</DESC>
// <VERS>END OF VERSION: 1.2.0</VERS>

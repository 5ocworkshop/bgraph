// <FILE>tests/classes/test_cls_dual_time_series.rs</FILE> - <DESC>Tests for DualTimeSeries widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: dual time series layout</WCTX>
// <CLOG>Initial layout tests for DualTimeSeries</CLOG>

use bgraph::{DualTimeSeries, DualTimeSeriesState, RenderMode, SplitDirection};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;

#[test]
fn test_dual_time_series_horizontal_split_renders_both() {
    let mut state = DualTimeSeriesState::with_ranges(10, (0.0, 1.0), (0.0, 1.0));
    state.push(1.0, 0.0);

    let widget = DualTimeSeries::new()
        .render_mode(RenderMode::Block)
        .split_direction(SplitDirection::Horizontal)
        .split_ratio(0.5)
        .gap(1);

    let area = Rect::new(0, 0, 6, 3);
    let mut buf = Buffer::empty(area);
    widget.render(area, &mut buf, &mut state);

    let left_symbol = buf.cell((0, 0)).unwrap().symbol();
    let right_symbol = buf.cell((3, 2)).unwrap().symbol();

    assert_eq!(left_symbol, "█");
    assert_eq!(right_symbol, "█");
}

// <FILE>tests/classes/test_cls_dual_time_series.rs</FILE> - <DESC>Tests for DualTimeSeries widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

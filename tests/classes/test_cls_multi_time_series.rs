// <FILE>tests/classes/test_cls_multi_time_series.rs</FILE> - <DESC>Tests for MultiTimeSeries widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: multi-series widgets</WCTX>
// <CLOG>Initial tests for MultiTimeSeries rendering</CLOG>

use bgraph::{MultiTimeSeries, MultiTimeSeriesState};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;

#[test]
fn test_multi_time_series_empty_styles_does_not_panic() {
    let mut state = MultiTimeSeriesState::with_range(1, 3, 0.0, 1.0);
    state.push(0, 0.5);

    let widget = MultiTimeSeries::new().styles(Vec::new());
    let area = Rect::new(0, 0, 3, 2);
    let mut buf = Buffer::empty(area);

    widget.render(area, &mut buf, &mut state);
}

// <FILE>tests/classes/test_cls_multi_time_series.rs</FILE> - <DESC>Tests for MultiTimeSeries widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>tests/classes/test_cls_time_series_state.rs</FILE> - <DESC>Tests for TimeSeriesState</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: time series state handling</WCTX>
// <CLOG>Initial tests for capacity edge cases</CLOG>

use bgraph::TimeSeriesState;

#[test]
fn test_time_series_state_capacity_zero() {
    let mut state = TimeSeriesState::new(0);
    state.push(1.0);
    assert_eq!(state.len(), 0);
    assert!(state.is_empty());
}

// <FILE>tests/classes/test_cls_time_series_state.rs</FILE> - <DESC>Tests for TimeSeriesState</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

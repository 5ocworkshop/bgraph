// <FILE>src/classes/cls_dual_time_series_state.rs</FILE> - <DESC>Dual time series synchronized state</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph roadmap: Dual graph support</WCTX>
// <CLOG>Initial implementation of DualTimeSeriesState</CLOG>

use crate::classes::TimeSeriesState;

/// State for dual time-series (two synchronized buffers)
///
/// Provides coordinated state management for two time-series buffers,
/// enabling dual time-series visualizations with synchronized push operations.
///
/// # Example
/// ```rust
/// use bgraph::DualTimeSeriesState;
///
/// let mut state = DualTimeSeriesState::new(100);
/// state.push(0.5, 0.8); // Push to both buffers
/// ```
#[derive(Debug, Clone)]
pub struct DualTimeSeriesState {
    /// Left time series state
    pub left: TimeSeriesState,
    /// Right time series state
    pub right: TimeSeriesState,
}

impl DualTimeSeriesState {
    /// Create dual state with same capacity for both
    pub fn new(capacity: usize) -> Self {
        Self {
            left: TimeSeriesState::new(capacity),
            right: TimeSeriesState::new(capacity),
        }
    }

    /// Create with explicit Y-ranges for each side
    pub fn with_ranges(capacity: usize, left_range: (f32, f32), right_range: (f32, f32)) -> Self {
        Self {
            left: TimeSeriesState::with_range(capacity, left_range.0, left_range.1),
            right: TimeSeriesState::with_range(capacity, right_range.0, right_range.1),
        }
    }

    /// Push values to both buffers simultaneously
    pub fn push(&mut self, left_value: f32, right_value: f32) {
        self.left.push(left_value);
        self.right.push(right_value);
    }

    /// Clear both buffers
    pub fn clear(&mut self) {
        self.left.clear();
        self.right.clear();
    }

    /// Check if both buffers are empty
    pub fn is_empty(&self) -> bool {
        self.left.is_empty() && self.right.is_empty()
    }
}

impl Default for DualTimeSeriesState {
    fn default() -> Self {
        Self::new(100)
    }
}

// <FILE>src/classes/cls_dual_time_series_state.rs</FILE> - <DESC>Dual time series synchronized state</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

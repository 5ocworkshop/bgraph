// <FILE>src/classes/cls_multi_time_series_state.rs</FILE> - <DESC>Multi time series state management</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph roadmap: Multi-series support</WCTX>
// <CLOG>Initial implementation of MultiTimeSeriesState</CLOG>

use crate::classes::TimeSeriesState;

/// State for multi-series time series
///
/// Manages multiple time-series buffers with shared Y-range calculation
/// and batch push operations. Useful for monitoring multiple CPU cores,
/// network interfaces, etc.
///
/// # Example
/// ```rust
/// use bgraph::MultiTimeSeriesState;
///
/// let mut state = MultiTimeSeriesState::with_range(4, 100, 0.0, 100.0);
/// state.set_label(0, "Core 0");
/// state.set_label(1, "Core 1");
/// state.push_all(&[45.0, 67.0, 23.0, 89.0]);
/// ```
#[derive(Debug, Clone)]
pub struct MultiTimeSeriesState {
    /// Individual series states
    pub series: Vec<TimeSeriesState>,
    /// Optional labels for each series
    labels: Vec<Option<String>>,
}

impl MultiTimeSeriesState {
    /// Create with specified number of series and capacity
    pub fn new(series_count: usize, capacity: usize) -> Self {
        Self {
            series: (0..series_count)
                .map(|_| TimeSeriesState::new(capacity))
                .collect(),
            labels: vec![None; series_count],
        }
    }

    /// Create with explicit Y-range shared by all series
    pub fn with_range(series_count: usize, capacity: usize, y_min: f32, y_max: f32) -> Self {
        Self {
            series: (0..series_count)
                .map(|_| TimeSeriesState::with_range(capacity, y_min, y_max))
                .collect(),
            labels: vec![None; series_count],
        }
    }

    /// Set label for a specific series
    pub fn set_label(&mut self, series_idx: usize, label: impl Into<String>) {
        if series_idx < self.labels.len() {
            self.labels[series_idx] = Some(label.into());
        }
    }

    /// Get label for a specific series
    pub fn get_label(&self, series_idx: usize) -> Option<&str> {
        self.labels.get(series_idx).and_then(|l| l.as_deref())
    }

    /// Get all labels
    pub fn labels(&self) -> &[Option<String>] {
        &self.labels
    }

    /// Push value to a specific series
    pub fn push(&mut self, series_idx: usize, value: f32) {
        if let Some(series) = self.series.get_mut(series_idx) {
            series.push(value);
        }
    }

    /// Push values to all series at once
    ///
    /// If fewer values than series are provided, remaining series are unchanged.
    pub fn push_all(&mut self, values: &[f32]) {
        for (series, value) in self.series.iter_mut().zip(values.iter()) {
            series.push(*value);
        }
    }

    /// Clear all series
    pub fn clear(&mut self) {
        for series in &mut self.series {
            series.clear();
        }
    }

    /// Number of series
    pub fn series_count(&self) -> usize {
        self.series.len()
    }

    /// Check if all series are empty
    pub fn is_empty(&self) -> bool {
        self.series.iter().all(|s| s.is_empty())
    }

    /// Calculate shared Y-range across all series
    ///
    /// Returns the min/max across all series data for consistent scaling.
    pub fn shared_y_range(&self) -> (f32, f32) {
        if self.series.is_empty() {
            return (0.0, 1.0);
        }

        let ranges: Vec<_> = self.series.iter().map(|s| s.y_range()).collect();

        let min = ranges
            .iter()
            .map(|r| r.0)
            .filter(|v| v.is_finite())
            .fold(f32::INFINITY, f32::min);
        let max = ranges
            .iter()
            .map(|r| r.1)
            .filter(|v| v.is_finite())
            .fold(f32::NEG_INFINITY, f32::max);

        if !min.is_finite() || !max.is_finite() {
            return (0.0, 1.0);
        }

        (min, max)
    }
}

impl Default for MultiTimeSeriesState {
    fn default() -> Self {
        Self::new(1, 100)
    }
}

// <FILE>src/classes/cls_multi_time_series_state.rs</FILE> - <DESC>Multi time series state management</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

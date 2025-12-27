// <FILE>src/classes/cls_time_series_state.rs</FILE> - <DESC>Time series state with O(1) ring buffer</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph roadmap: Scrolling time series</WCTX>
// <CLOG>Handle zero-capacity buffers safely</CLOG>

use std::collections::VecDeque;

use crate::traits::DataSource;

/// Time-series data buffer with O(1) push/pop operations
///
/// Uses a ring buffer internally for efficient scrolling. Implements `DataSource`
/// for seamless integration with the existing `Graph` widget.
///
/// # Example
/// ```rust
/// use bgraph::TimeSeriesState;
///
/// let mut state = TimeSeriesState::new(100); // Store 100 samples
/// state.push(0.5);
/// state.push(0.8);
/// assert_eq!(state.len(), 2);
/// ```
#[derive(Debug, Clone)]
pub struct TimeSeriesState {
    /// Ring buffer of values (fixed capacity)
    buffer: VecDeque<f32>,
    /// Maximum number of samples to store
    capacity: usize,
    /// Y-axis range (auto-scales if None)
    y_range: Option<(f32, f32)>,
}

impl TimeSeriesState {
    /// Create a new time-series state with given capacity
    ///
    /// # Example
    /// ```rust
    /// use bgraph::TimeSeriesState;
    /// let state = TimeSeriesState::new(100); // Store 100 samples
    /// ```
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            y_range: None,
        }
    }

    /// Create with explicit Y-axis range
    ///
    /// # Example
    /// ```rust
    /// use bgraph::TimeSeriesState;
    /// let state = TimeSeriesState::with_range(100, 0.0, 100.0); // CPU %
    /// ```
    pub fn with_range(capacity: usize, y_min: f32, y_max: f32) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            y_range: Some((y_min, y_max)),
        }
    }

    /// Push a new value (O(1) operation)
    ///
    /// If at capacity, oldest value is dropped.
    ///
    /// # Example
    /// ```rust
    /// use bgraph::TimeSeriesState;
    /// let mut state = TimeSeriesState::new(100);
    /// state.push(42.0);
    /// ```
    pub fn push(&mut self, value: f32) {
        if self.capacity == 0 {
            return;
        }
        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front(); // O(1) with VecDeque
        }
        self.buffer.push_back(value);
    }

    /// Push multiple values at once
    pub fn push_many(&mut self, values: impl IntoIterator<Item = f32>) {
        for value in values {
            self.push(value);
        }
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    /// Current number of samples
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Get the capacity
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Get the current Y-axis range
    ///
    /// Returns explicit range if set, otherwise auto-calculated from data.
    pub fn y_range(&self) -> (f32, f32) {
        if let Some(range) = self.y_range {
            return range;
        }

        // Auto-calculate from data
        if self.buffer.is_empty() {
            return (0.0, 1.0);
        }

        let min = self
            .buffer
            .iter()
            .cloned()
            .filter(|v| v.is_finite())
            .fold(f32::INFINITY, f32::min);
        let max = self
            .buffer
            .iter()
            .cloned()
            .filter(|v| v.is_finite())
            .fold(f32::NEG_INFINITY, f32::max);

        // Handle edge cases
        if !min.is_finite() || !max.is_finite() {
            return (0.0, 1.0);
        }

        // Add 10% padding
        let range = max - min;
        let padding = if range.abs() < 0.0001 {
            0.5
        } else {
            range * 0.1
        };
        (min - padding, max + padding)
    }

    /// Sample value at normalized position (0.0 = oldest, 1.0 = newest)
    ///
    /// Uses linear interpolation between samples for smooth rendering.
    fn sample_internal(&self, x: f32) -> f32 {
        if self.buffer.is_empty() {
            return 0.0;
        }

        if self.buffer.len() == 1 {
            return self.buffer[0];
        }

        let x = x.clamp(0.0, 1.0);
        let float_idx = x * (self.buffer.len() - 1) as f32;
        let idx_low = float_idx.floor() as usize;
        let idx_high = (idx_low + 1).min(self.buffer.len() - 1);
        let fraction = float_idx.fract();

        // Linear interpolation between samples
        let v_low = self.buffer[idx_low];
        let v_high = self.buffer[idx_high];
        v_low + (v_high - v_low) * fraction
    }
}

impl DataSource for TimeSeriesState {
    fn sample(&self, x: f32) -> f32 {
        self.sample_internal(x)
    }
}

impl Default for TimeSeriesState {
    fn default() -> Self {
        Self::new(100)
    }
}

// <FILE>src/classes/cls_time_series_state.rs</FILE> - <DESC>Time series state with O(1) ring buffer</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

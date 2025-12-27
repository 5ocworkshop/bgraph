// <FILE>src/classes/cls_mini_time_series_state.rs</FILE> - <DESC>Ring buffer state for MiniTimeSeries</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Handle zero-capacity buffers and add indexed access</CLOG>

//! State management for [`MiniTimeSeries`](super::MiniTimeSeries).
//!
//! Uses a ring buffer (VecDeque) for O(1) push/pop operations,
//! automatically discarding the oldest value when capacity is reached.
//!
//! # Example
//!
//! ```rust
//! use bgraph::MiniTimeSeriesState;
//!
//! let mut state = MiniTimeSeriesState::with_range(50, 0.0, 100.0);
//!
//! // Push new values (oldest auto-removed at capacity)
//! state.push(42.0);
//! state.push(65.0);
//! ```

use std::collections::VecDeque;

/// Ring buffer state for single-row braille sparklines.
///
/// Stores values for [`MiniTimeSeries`](super::MiniTimeSeries) rendering.
/// When capacity is reached, the oldest value is automatically dropped.
#[derive(Debug, Clone)]
pub struct MiniTimeSeriesState {
    buffer: VecDeque<f32>,
    capacity: usize,
    y_range: (f32, f32),
}

impl MiniTimeSeriesState {
    /// Create a new state with the given capacity and default Y range (0-100).
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            y_range: (0.0, 100.0),
        }
    }

    /// Create a new state with the given capacity and Y range.
    pub fn with_range(capacity: usize, y_min: f32, y_max: f32) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            y_range: (y_min, y_max),
        }
    }

    /// Push a new value. If at capacity, the oldest value is dropped.
    pub fn push(&mut self, value: f32) {
        if self.capacity == 0 {
            return;
        }
        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front();
        }
        self.buffer.push_back(value);
    }

    /// Get the current number of values.
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Check if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Get the buffer capacity.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Get the Y-axis range.
    pub fn y_range(&self) -> (f32, f32) {
        self.y_range
    }

    /// Set the Y-axis range.
    pub fn set_y_range(&mut self, min: f32, max: f32) {
        self.y_range = (min, max);
    }

    /// Iterate over values from oldest to newest.
    pub fn iter(&self) -> impl Iterator<Item = &f32> {
        self.buffer.iter()
    }

    /// Get a value by index (0 = oldest). Returns None if out of range.
    pub fn get(&self, index: usize) -> Option<f32> {
        self.buffer.get(index).copied()
    }
}

// <FILE>src/classes/cls_mini_time_series_state.rs</FILE> - <DESC>Ring buffer state for MiniTimeSeries</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

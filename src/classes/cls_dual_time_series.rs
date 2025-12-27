// <FILE>src/classes/cls_dual_time_series.rs</FILE> - <DESC>StatefulWidget for dual time series</DESC>
// <VERS>VERSION: 2.0.1</VERS>
// <WCTX>bgraph: Vertical split support for dual graphs</WCTX>
// <CLOG>Document split_ratio clamping behavior</CLOG>

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{StatefulWidget, Widget},
};

use crate::classes::{ColorGradient, DualGraph, DualTimeSeriesState};
use crate::types::{RenderMode, SplitDirection};

/// Dual time-series widget (stateful)
///
/// Renders two time-series graphs in a split layout (horizontal or vertical).
/// Implements `StatefulWidget` for ratatui's stateful rendering pattern.
///
/// # Example
/// ```rust
/// use bgraph::{DualTimeSeries, DualTimeSeriesState, SplitDirection};
/// use ratatui::style::{Color, Style};
///
/// let mut state = DualTimeSeriesState::new(100);
/// state.push(0.5, 0.8);
///
/// // Horizontal split (left | right)
/// let graph = DualTimeSeries::new()
///     .split_direction(SplitDirection::Horizontal);
///
/// // Vertical split (top / bottom)
/// let graph = DualTimeSeries::new()
///     .split_direction(SplitDirection::Vertical);
///
/// // Render with: frame.render_stateful_widget(graph, area, &mut state);
/// ```
#[derive(Debug, Clone)]
pub struct DualTimeSeries {
    left_style: Style,
    right_style: Style,
    split_ratio: f32,
    split_direction: SplitDirection,
    gap: u16,
    render_mode: RenderMode,
    left_gradient: Option<ColorGradient>,
    right_gradient: Option<ColorGradient>,
}

impl Default for DualTimeSeries {
    fn default() -> Self {
        Self::new()
    }
}

impl DualTimeSeries {
    /// Create a new dual time-series widget
    pub fn new() -> Self {
        Self {
            left_style: Style::default().fg(Color::Green),
            right_style: Style::default().fg(Color::Cyan),
            split_ratio: 0.5,
            split_direction: SplitDirection::default(),
            gap: 1,
            render_mode: RenderMode::Braille,
            left_gradient: None,
            right_gradient: None,
        }
    }

    /// Set left graph style
    pub fn left_style(mut self, style: Style) -> Self {
        self.left_style = style;
        self
    }

    /// Set right graph style
    pub fn right_style(mut self, style: Style) -> Self {
        self.right_style = style;
        self
    }

    /// Set split ratio (clamped to 0.1-0.9, default 0.5)
    ///
    /// For horizontal: controls width ratio. For vertical: controls height ratio.
    pub fn split_ratio(mut self, ratio: f32) -> Self {
        self.split_ratio = ratio.clamp(0.1, 0.9);
        self
    }

    /// Set split direction (horizontal or vertical)
    ///
    /// - `Horizontal`: left | right (default)
    /// - `Vertical`: top / bottom
    pub fn split_direction(mut self, direction: SplitDirection) -> Self {
        self.split_direction = direction;
        self
    }

    /// Set gap between graphs in cells
    pub fn gap(mut self, gap: u16) -> Self {
        self.gap = gap;
        self
    }

    /// Set left graph gradient
    pub fn left_gradient(mut self, gradient: ColorGradient) -> Self {
        self.left_gradient = Some(gradient);
        self
    }

    /// Set right graph gradient
    pub fn right_gradient(mut self, gradient: ColorGradient) -> Self {
        self.right_gradient = Some(gradient);
        self
    }

    /// Set render mode for both graphs
    pub fn render_mode(mut self, mode: RenderMode) -> Self {
        self.render_mode = mode;
        self
    }
}

impl StatefulWidget for DualTimeSeries {
    type State = DualTimeSeriesState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if state.is_empty() {
            return;
        }

        let left_y_range = state.left.y_range();
        let right_y_range = state.right.y_range();

        let mut dual = DualGraph::new(&state.left, &state.right)
            .left_style(self.left_style)
            .right_style(self.right_style)
            .left_y_range(left_y_range.0, left_y_range.1)
            .right_y_range(right_y_range.0, right_y_range.1)
            .split_ratio(self.split_ratio)
            .split_direction(self.split_direction)
            .gap(self.gap)
            .render_mode(self.render_mode);

        if let Some(gradient) = self.left_gradient {
            dual = dual.left_gradient(gradient);
        }

        if let Some(gradient) = self.right_gradient {
            dual = dual.right_gradient(gradient);
        }

        dual.render(area, buf);
    }
}

// <FILE>src/classes/cls_dual_time_series.rs</FILE> - <DESC>StatefulWidget for dual time series</DESC>
// <VERS>END OF VERSION: 2.0.1</VERS>

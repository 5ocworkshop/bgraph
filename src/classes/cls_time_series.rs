// <FILE>src/classes/cls_time_series.rs</FILE> - <DESC>StatefulWidget for scrolling time series</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added gradient_mode for position-based coloring</CLOG>

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{StatefulWidget, Widget},
};

use crate::classes::{ColorGradient, Graph, TimeSeriesState};
use crate::types::{GradientMode, RenderMode};

/// Scrolling time-series graph widget
///
/// Renders a time-series from a `TimeSeriesState` with automatic scrolling.
/// Implements `StatefulWidget` for ratatui's stateful rendering pattern.
///
/// # Example
/// ```rust
/// use bgraph::{TimeSeries, TimeSeriesState};
/// use ratatui::style::{Color, Style};
///
/// // Create state (typically in your app state)
/// let mut graph_state = TimeSeriesState::new(100);
/// graph_state.push(0.5);
///
/// // Create widget
/// let graph = TimeSeries::new()
///     .style(Style::default().fg(Color::Cyan));
///
/// // Render with: frame.render_stateful_widget(graph, area, &mut graph_state);
/// ```
#[derive(Debug, Clone)]
pub struct TimeSeries {
    style: Style,
    render_mode: RenderMode,
    gradient: Option<ColorGradient>,
    gradient_mode: GradientMode,
    show_zero_line: bool,
    zero_line_style: Style,
}

impl Default for TimeSeries {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeSeries {
    /// Create a new time-series widget
    pub fn new() -> Self {
        Self {
            style: Style::default().fg(Color::Cyan),
            render_mode: RenderMode::Braille,
            gradient: None,
            gradient_mode: GradientMode::default(),
            show_zero_line: false,
            zero_line_style: Style::default().fg(Color::DarkGray),
        }
    }

    /// Set the graph style
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Set rendering mode
    pub fn render_mode(mut self, mode: RenderMode) -> Self {
        self.render_mode = mode;
        self
    }

    /// Set color gradient for value-based coloring
    pub fn gradient(mut self, gradient: ColorGradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Set gradient mode (Value or Position).
    ///
    /// - `GradientMode::Value`: Color based on data value (default)
    /// - `GradientMode::Position`: Color based on row position (btop-style)
    pub fn gradient_mode(mut self, mode: GradientMode) -> Self {
        self.gradient_mode = mode;
        self
    }

    /// Enable zero-line display
    pub fn show_zero_line(mut self, show: bool) -> Self {
        self.show_zero_line = show;
        self
    }

    /// Set zero-line style
    pub fn zero_line_style(mut self, style: Style) -> Self {
        self.zero_line_style = style;
        self
    }
}

impl StatefulWidget for TimeSeries {
    type State = TimeSeriesState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if area.width == 0 || area.height == 0 || state.is_empty() {
            return;
        }

        // Use existing Graph rendering internally
        let y_range = state.y_range();
        let mut graph = Graph::new(state)
            .x_range(0.0, 1.0)
            .y_range(y_range.0, y_range.1)
            .style(self.style)
            .render_mode(self.render_mode)
            .gradient_mode(self.gradient_mode)
            .show_zero_line(self.show_zero_line)
            .zero_line_style(self.zero_line_style);

        if let Some(gradient) = self.gradient {
            graph = graph.gradient(gradient);
        }

        graph.render(area, buf);
    }
}

// <FILE>src/classes/cls_time_series.rs</FILE> - <DESC>StatefulWidget for scrolling time series</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

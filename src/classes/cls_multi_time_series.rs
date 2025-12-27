// <FILE>src/classes/cls_multi_time_series.rs</FILE> - <DESC>StatefulWidget for multi time series</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph roadmap: Multi-series support</WCTX>
// <CLOG>Guard empty style palettes to avoid panic</CLOG>

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{StatefulWidget, Widget},
};

use crate::classes::{ColorGradient, MultiGraph, MultiTimeSeriesState, Series};
use crate::types::{LegendPosition, RenderMode};

/// Multi-series time-series widget (stateful)
///
/// Renders multiple time-series on the same graph with automatic style cycling
/// and shared Y-range calculation.
///
/// # Example
/// ```rust
/// use bgraph::{MultiTimeSeries, MultiTimeSeriesState, LegendPosition};
///
/// let mut state = MultiTimeSeriesState::with_range(4, 100, 0.0, 100.0);
/// for i in 0..4 {
///     state.set_label(i, format!("Core {}", i));
/// }
///
/// let graph = MultiTimeSeries::new()
///     .show_legend(true)
///     .legend_position(LegendPosition::TopRight);
///
/// // Render with: frame.render_stateful_widget(graph, area, &mut state);
/// ```
#[derive(Debug, Clone)]
pub struct MultiTimeSeries {
    styles: Vec<Style>,
    gradients: Vec<Option<ColorGradient>>,
    render_mode: RenderMode,
    show_legend: bool,
    legend_position: LegendPosition,
}

impl Default for MultiTimeSeries {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiTimeSeries {
    /// Create a new multi-series widget with default color palette
    pub fn new() -> Self {
        Self {
            styles: vec![
                Style::default().fg(Color::Red),
                Style::default().fg(Color::Green),
                Style::default().fg(Color::Blue),
                Style::default().fg(Color::Yellow),
                Style::default().fg(Color::Cyan),
                Style::default().fg(Color::Magenta),
            ],
            gradients: Vec::new(),
            render_mode: RenderMode::Braille,
            show_legend: false,
            legend_position: LegendPosition::TopRight,
        }
    }

    /// Set styles for series (cycles if fewer styles than series)
    pub fn styles(mut self, styles: Vec<Style>) -> Self {
        self.styles = styles;
        self
    }

    /// Set gradient for a specific series index
    pub fn gradient(mut self, series_idx: usize, gradient: ColorGradient) -> Self {
        while self.gradients.len() <= series_idx {
            self.gradients.push(None);
        }
        self.gradients[series_idx] = Some(gradient);
        self
    }

    /// Set render mode
    pub fn render_mode(mut self, mode: RenderMode) -> Self {
        self.render_mode = mode;
        self
    }

    /// Enable/disable legend display
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Set legend position
    pub fn legend_position(mut self, position: LegendPosition) -> Self {
        self.legend_position = position;
        self
    }
}

impl StatefulWidget for MultiTimeSeries {
    type State = MultiTimeSeriesState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if state.is_empty() {
            return;
        }

        let y_range = state.shared_y_range();

        let mut multi = MultiGraph::new()
            .y_range(y_range.0, y_range.1)
            .render_mode(self.render_mode)
            .show_legend(self.show_legend)
            .legend_position(self.legend_position);

        for (i, series_state) in state.series.iter().enumerate() {
            let style = if self.styles.is_empty() {
                Style::default()
            } else {
                self.styles
                    .get(i % self.styles.len())
                    .copied()
                    .unwrap_or_default()
            };

            let mut series = Series::new(series_state).style(style);

            if let Some(Some(gradient)) = self.gradients.get(i) {
                series = series.gradient(gradient.clone());
            }

            if let Some(label) = state.get_label(i) {
                series = series.label(label);
            }

            multi = multi.add_series(series);
        }

        multi.render(area, buf);
    }
}

// <FILE>src/classes/cls_multi_time_series.rs</FILE> - <DESC>StatefulWidget for multi time series</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

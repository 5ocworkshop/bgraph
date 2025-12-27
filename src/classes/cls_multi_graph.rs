// <FILE>src/classes/cls_multi_graph.rs</FILE> - <DESC>Multi-series overlay graph widget</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph roadmap: Multi-series support</WCTX>
// <CLOG>Use unicode display width for legend sizing</CLOG>

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};
use unicode_width::UnicodeWidthStr;

use crate::classes::{Graph, Series};
use crate::types::{LegendPosition, RenderMode};

/// Multi-series overlay graph widget
///
/// Renders multiple data series on the same graph area with optional legend.
/// Series are rendered in order - later series overlay earlier ones.
///
/// # Example
/// ```rust
/// use bgraph::{MultiGraph, Series, FnDataSource};
/// use ratatui::style::{Color, Style};
///
/// let cpu0 = FnDataSource::new(|x| (x * 3.14).sin() * 50.0 + 50.0);
/// let cpu1 = FnDataSource::new(|x| (x * 3.14 + 1.0).sin() * 50.0 + 50.0);
///
/// let graph = MultiGraph::new()
///     .add_series(Series::new(&cpu0).style(Style::default().fg(Color::Red)).label("CPU 0"))
///     .add_series(Series::new(&cpu1).style(Style::default().fg(Color::Green)).label("CPU 1"))
///     .y_range(0.0, 100.0)
///     .show_legend(true);
/// ```
pub struct MultiGraph<'a> {
    series: Vec<Series<'a>>,
    x_range: (f32, f32),
    y_range: (f32, f32),
    render_mode: RenderMode,
    show_legend: bool,
    legend_position: LegendPosition,
}

impl<'a> Default for MultiGraph<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> MultiGraph<'a> {
    /// Create a new multi-series graph
    pub fn new() -> Self {
        Self {
            series: Vec::new(),
            x_range: (0.0, 1.0),
            y_range: (-1.0, 1.0),
            render_mode: RenderMode::Braille,
            show_legend: false,
            legend_position: LegendPosition::TopRight,
        }
    }

    /// Add a series to the graph
    ///
    /// Series are rendered in the order added (later = on top).
    pub fn add_series(mut self, series: Series<'a>) -> Self {
        self.series.push(series);
        self
    }

    /// Set X-axis range
    pub fn x_range(mut self, start: f32, end: f32) -> Self {
        self.x_range = (start, end);
        self
    }

    /// Set Y-axis range (shared by all series)
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.y_range = (min, max);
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

    /// Calculate the width needed for the legend
    fn calculate_legend_width(&self) -> u16 {
        self.series
            .iter()
            .filter_map(|s| s.label.as_ref())
            .map(|l| l.width() as u16 + 3) // "* label"
            .max()
            .unwrap_or(0)
            .min(20) // Max legend width
    }

    /// Render the legend
    fn render_legend(&self, area: Rect, buf: &mut Buffer) {
        let labeled_series: Vec<_> = self.series.iter().filter(|s| s.label.is_some()).collect();

        for (i, series) in labeled_series.iter().enumerate() {
            if i as u16 >= area.height {
                break;
            }

            let y = match self.legend_position {
                LegendPosition::TopRight | LegendPosition::TopLeft => area.y + i as u16,
                LegendPosition::BottomRight | LegendPosition::BottomLeft => {
                    area.y + area.height.saturating_sub(1 + i as u16)
                }
            };

            if let Some(ref label) = series.label {
                // Draw color indicator
                if let Some(cell) = buf.cell_mut((area.x, y)) {
                    cell.set_char('*');
                    cell.set_style(series.style);
                }

                // Draw label
                let label_text: String = label
                    .chars()
                    .take(area.width.saturating_sub(2) as usize)
                    .collect();
                for (j, ch) in label_text.chars().enumerate() {
                    if let Some(cell) = buf.cell_mut((area.x + 2 + j as u16, y)) {
                        cell.set_char(ch);
                        cell.set_style(Style::default().fg(Color::White));
                    }
                }
            }
        }
    }
}

impl Widget for MultiGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.series.is_empty() {
            return;
        }

        // Calculate graph area (reserve space for legend if needed)
        let (graph_area, legend_area) =
            if self.show_legend && self.series.iter().any(|s| s.label.is_some()) {
                let legend_width = self.calculate_legend_width();
                if legend_width == 0 || area.width <= legend_width + 2 {
                    (area, None)
                } else {
                    match self.legend_position {
                        LegendPosition::TopRight | LegendPosition::BottomRight => {
                            let graph_width = area.width.saturating_sub(legend_width + 1);
                            (
                                Rect::new(area.x, area.y, graph_width, area.height),
                                Some(Rect::new(
                                    area.x + graph_width + 1,
                                    area.y,
                                    legend_width,
                                    area.height,
                                )),
                            )
                        }
                        LegendPosition::TopLeft | LegendPosition::BottomLeft => {
                            let graph_x = area.x + legend_width + 1;
                            let graph_width = area.width.saturating_sub(legend_width + 1);
                            (
                                Rect::new(graph_x, area.y, graph_width, area.height),
                                Some(Rect::new(area.x, area.y, legend_width, area.height)),
                            )
                        }
                    }
                }
            } else {
                (area, None)
            };

        // Render each series (in order, so later series overlay earlier)
        for series in &self.series {
            let mut graph = Graph::new(series.data)
                .x_range(self.x_range.0, self.x_range.1)
                .y_range(self.y_range.0, self.y_range.1)
                .style(series.style)
                .render_mode(self.render_mode)
                .show_zero_line(false);

            if let Some(ref gradient) = series.gradient {
                graph = graph.gradient(gradient.clone());
            }

            graph.render(graph_area, buf);
        }

        // Render legend if enabled
        if let Some(legend_area) = legend_area {
            self.render_legend(legend_area, buf);
        }
    }
}

// <FILE>src/classes/cls_multi_graph.rs</FILE> - <DESC>Multi-series overlay graph widget</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

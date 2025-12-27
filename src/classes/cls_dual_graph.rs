// <FILE>src/classes/cls_dual_graph.rs</FILE> - <DESC>Side-by-side or stacked dual graph widget</DESC>
// <VERS>VERSION: 2.0.1</VERS>
// <WCTX>bgraph: Vertical split support for dual graphs</WCTX>
// <CLOG>Document split_ratio clamping behavior</CLOG>

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use crate::classes::{ColorGradient, Graph};
use crate::traits::DataSource;
use crate::types::{RenderMode, SplitDirection};

/// Dual graph widget for split rendering (horizontal or vertical)
///
/// Renders two data sources in a split layout, enabling btop-style
/// dual visualizations (e.g., CPU/GPU, upload/download).
///
/// # Example
/// ```rust
/// use bgraph::{DualGraph, FnDataSource, SplitDirection};
/// use ratatui::style::{Color, Style};
///
/// let left_data = FnDataSource::new(|x| x);
/// let right_data = FnDataSource::new(|x| 1.0 - x);
///
/// // Horizontal split (left | right)
/// let dual = DualGraph::new(&left_data, &right_data)
///     .split_direction(SplitDirection::Horizontal)
///     .split_ratio(0.5);
///
/// // Vertical split (top / bottom)
/// let dual = DualGraph::new(&left_data, &right_data)
///     .split_direction(SplitDirection::Vertical)
///     .split_ratio(0.5);
/// ```
pub struct DualGraph<'a> {
    left_data: &'a dyn DataSource,
    right_data: &'a dyn DataSource,
    left_style: Style,
    right_style: Style,
    left_y_range: (f32, f32),
    right_y_range: (f32, f32),
    x_range: (f32, f32),
    split_ratio: f32,
    split_direction: SplitDirection,
    render_mode: RenderMode,
    left_gradient: Option<ColorGradient>,
    right_gradient: Option<ColorGradient>,
    gap: u16,
}

impl<'a> DualGraph<'a> {
    /// Create a new dual graph with two data sources
    pub fn new(left: &'a dyn DataSource, right: &'a dyn DataSource) -> Self {
        Self {
            left_data: left,
            right_data: right,
            left_style: Style::default().fg(Color::Green),
            right_style: Style::default().fg(Color::Cyan),
            left_y_range: (-1.0, 1.0),
            right_y_range: (-1.0, 1.0),
            x_range: (0.0, 1.0),
            split_ratio: 0.5,
            split_direction: SplitDirection::default(),
            render_mode: RenderMode::Braille,
            left_gradient: None,
            right_gradient: None,
            gap: 1,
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

    /// Set left graph Y-axis range
    pub fn left_y_range(mut self, min: f32, max: f32) -> Self {
        self.left_y_range = (min, max);
        self
    }

    /// Set right graph Y-axis range
    pub fn right_y_range(mut self, min: f32, max: f32) -> Self {
        self.right_y_range = (min, max);
        self
    }

    /// Set Y-axis range for both graphs (enables shared range mode)
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.left_y_range = (min, max);
        self.right_y_range = (min, max);
        self
    }

    /// Set X-axis range for both graphs
    pub fn x_range(mut self, start: f32, end: f32) -> Self {
        self.x_range = (start, end);
        self
    }

    /// Set split ratio (clamped to 0.1-0.9, default 0.5)
    ///
    /// For horizontal: 0.3 means left gets 30%, right gets 70%.
    /// For vertical: 0.3 means top gets 30%, bottom gets 70%.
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

    /// Set gap between graphs in cells (default: 1)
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

impl Widget for DualGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < 2 || area.height < 2 {
            return;
        }

        // Calculate split areas based on direction
        let (first_area, second_area) = match self.split_direction {
            SplitDirection::Horizontal => {
                let usable_width = area.width.saturating_sub(self.gap);
                let first_width = ((usable_width as f32 * self.split_ratio) as u16).max(1);
                let second_width = usable_width.saturating_sub(first_width).max(1);

                let first = Rect::new(area.x, area.y, first_width, area.height);
                let second = Rect::new(
                    area.x + first_width + self.gap,
                    area.y,
                    second_width,
                    area.height,
                );
                (first, second)
            }
            SplitDirection::Vertical => {
                let usable_height = area.height.saturating_sub(self.gap);
                let first_height = ((usable_height as f32 * self.split_ratio) as u16).max(1);
                let second_height = usable_height.saturating_sub(first_height).max(1);

                let first = Rect::new(area.x, area.y, area.width, first_height);
                let second = Rect::new(
                    area.x,
                    area.y + first_height + self.gap,
                    area.width,
                    second_height,
                );
                (first, second)
            }
        };

        // Render first graph (left or top)
        let mut first_graph = Graph::new(self.left_data)
            .x_range(self.x_range.0, self.x_range.1)
            .y_range(self.left_y_range.0, self.left_y_range.1)
            .style(self.left_style)
            .render_mode(self.render_mode)
            .show_zero_line(false);

        if let Some(gradient) = self.left_gradient {
            first_graph = first_graph.gradient(gradient);
        }

        first_graph.render(first_area, buf);

        // Render second graph (right or bottom)
        let mut second_graph = Graph::new(self.right_data)
            .x_range(self.x_range.0, self.x_range.1)
            .y_range(self.right_y_range.0, self.right_y_range.1)
            .style(self.right_style)
            .render_mode(self.render_mode)
            .show_zero_line(false);

        if let Some(gradient) = self.right_gradient {
            second_graph = second_graph.gradient(gradient);
        }

        second_graph.render(second_area, buf);
    }
}

// <FILE>src/classes/cls_dual_graph.rs</FILE> - <DESC>Side-by-side or stacked dual graph widget</DESC>
// <VERS>END OF VERSION: 2.0.1</VERS>

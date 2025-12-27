// <FILE>src/classes/cls_graph.rs</FILE> - <DESC>Main Graph widget class</DESC>
// <VERS>VERSION: 1.5.0</VERS>
// <WCTX>bgraph: btop-inspired gradient modes</WCTX>
// <CLOG>Hardened range handling and x-axis sampling</CLOG>

use crate::classes::ColorGradient;
use crate::functions::{render_block, render_braille};
use crate::traits::DataSource;
use crate::types::{GradientMode, RenderMode};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

/// Braille-based graph widget for terminal UIs
///
/// Creates smooth, filled area graphs using btop-style Braille rendering.
/// Each character encodes a transition from previous to current value using
/// a 5×5 lookup table.
///
/// # Examples
///
/// ```rust
/// use bgraph::{Graph, DataSource};
/// use ratatui::style::{Color, Style};
///
/// struct MyData;
/// impl DataSource for MyData {
///     fn sample(&self, x: f32) -> f32 {
///         x.sin()
///     }
/// }
///
/// let graph = Graph::new(&MyData)
///     .style(Style::default().fg(Color::Cyan))
///     .x_range(0.0, 6.28)
///     .y_range(-1.5, 1.5);
/// ```
pub struct Graph<'a> {
    pub(crate) data: &'a dyn DataSource,
    pub(crate) x_range: (f32, f32),
    pub(crate) y_range: (f32, f32),
    pub(crate) style: Style,
    pub(crate) render_mode: RenderMode,
    pub(crate) wave_char: char,
    pub(crate) show_zero_line: bool,
    pub(crate) zero_line_style: Style,
    pub(crate) gradient: Option<ColorGradient>,
    pub(crate) gradient_mode: GradientMode,
    pub(crate) invert_y: bool,
}

impl<'a> Graph<'a> {
    /// Create a new graph with the given data source
    pub fn new(data: &'a dyn DataSource) -> Self {
        Self {
            data,
            x_range: (0.0, 1.0),
            y_range: (-1.0, 1.0),
            style: Style::default().fg(Color::Cyan),
            render_mode: RenderMode::Braille,
            wave_char: '█',
            show_zero_line: true,
            zero_line_style: Style::default().fg(Color::DarkGray),
            gradient: None,
            gradient_mode: GradientMode::default(),
            invert_y: false,
        }
    }

    /// Set the horizontal range (x-axis)
    pub fn x_range(mut self, start: f32, end: f32) -> Self {
        self.x_range = (start, end);
        self
    }

    /// Set the vertical range (y-axis)
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.y_range = (min, max);
        self
    }

    /// Set the graph style (color, modifiers, etc.)
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Set the rendering mode (Braille or Block)
    pub fn render_mode(mut self, mode: RenderMode) -> Self {
        self.render_mode = mode;
        self
    }

    /// Set the character used for Block mode rendering
    pub fn wave_char(mut self, c: char) -> Self {
        self.wave_char = c;
        self
    }

    /// Enable or disable the zero-line
    pub fn show_zero_line(mut self, show: bool) -> Self {
        self.show_zero_line = show;
        self
    }

    /// Set the zero-line style
    pub fn zero_line_style(mut self, style: Style) -> Self {
        self.zero_line_style = style;
        self
    }

    /// Set a color gradient for value-based coloring
    pub fn gradient(mut self, gradient: ColorGradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Set the gradient coloring mode
    ///
    /// - `GradientMode::Value` (default): Color based on data value at each position.
    ///   More information-dense as color encodes actual values.
    /// - `GradientMode::Position`: Color based on vertical row position (btop-style).
    ///   Top rows get "hot" colors, bottom rows get "cool" colors.
    ///   More intuitive as "higher = hotter" physically matches the graph.
    pub fn gradient_mode(mut self, mode: GradientMode) -> Self {
        self.gradient_mode = mode;
        self
    }

    /// Invert the Y-axis fill direction (fill from top down instead of bottom up)
    ///
    /// When enabled, the graph fills downward from the top of the area.
    /// Useful for mirrored visualizations where data extends downward from a zero line.
    pub fn invert_y(mut self, invert: bool) -> Self {
        self.invert_y = invert;
        self
    }

    /// Map a value to a Y coordinate within the area (Block mode)
    fn value_to_y(&self, value: f32, height: u16) -> u16 {
        let (min, max) = self.y_range;
        let range = max - min;
        if !range.is_finite() || range.abs() < 0.0001 || !value.is_finite() {
            return height / 2;
        }
        let normalized = (value - min) / range;
        let clamped = normalized.clamp(0.0, 1.0);
        ((1.0 - clamped) * (height - 1) as f32) as u16
    }

    /// Map an X coordinate to a value in x_range
    fn x_to_value(&self, x: u16, width: u16) -> f32 {
        let (start, end) = self.x_range;
        let denom = if width > 1 { (width - 1) as f32 } else { 1.0 };
        let normalized = x as f32 / denom;
        start + normalized * (end - start)
    }

    /// Map a value to a vertical level (0-4) for Braille rendering
    fn value_to_level(&self, value: f32, height: u16, cell_y: u16) -> usize {
        let (min, max) = self.y_range;
        let range = max - min;

        if !range.is_finite() || range.abs() < 0.0001 || !value.is_finite() {
            return 2;
        }

        let normalized = ((value - min) / range).clamp(0.0, 1.0);

        // When inverted, flip the cell_y to process from top instead of bottom
        // This makes high values fill cells near the top of the area
        let effective_cell_y = if self.invert_y {
            height.saturating_sub(1) - cell_y
        } else {
            cell_y
        };

        let pixel_value = normalized * 100.0;

        let cell_top = if height > 1 {
            100.0 * (height - effective_cell_y) as f32 / height as f32
        } else {
            100.0
        };
        let cell_bottom = if height > 1 {
            100.0 * (height - effective_cell_y - 1) as f32 / height as f32
        } else {
            0.0
        };

        if pixel_value >= cell_top {
            4
        } else if pixel_value <= cell_bottom {
            0
        } else {
            let cell_range = cell_top - cell_bottom;
            let position = (pixel_value - cell_bottom) / cell_range;
            ((position * 4.0).round() as usize).clamp(0, 4)
        }
    }
}

impl Widget for Graph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        match self.render_mode {
            RenderMode::Braille => {
                render_braille(
                    area,
                    buf,
                    self.data,
                    self.x_range,
                    self.y_range,
                    self.style,
                    &self.gradient,
                    self.gradient_mode,
                    self.show_zero_line,
                    self.zero_line_style,
                    |v, h, c| self.value_to_level(v, h, c),
                    self.invert_y,
                );
            }
            RenderMode::Block => {
                render_block(
                    area,
                    buf,
                    self.data,
                    self.x_range,
                    self.style,
                    self.wave_char,
                    self.show_zero_line,
                    self.zero_line_style,
                    |v, h| self.value_to_y(v, h),
                    |x, w| self.x_to_value(x, w),
                );
            }
        }
    }
}

// <FILE>src/classes/cls_graph.rs</FILE> - <DESC>Main Graph widget class</DESC>
// <VERS>END OF VERSION: 1.5.0</VERS>

// <FILE>src/classes/cls_mini_graph.rs</FILE> - <DESC>1-row braille sparkline widget</DESC>
// <VERS>VERSION: 1.2.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Reuse shared braille tables and add normalization guards</CLOG>

//! Single-row braille sparkline widget.
//!
//! Inspired by btop's per-core CPU mini-graphs. Each braille character
//! encodes two data points (prev→current), with per-character coloring
//! based on the maximum of the two values.
//!
//! # Example
//!
//! ```rust
//! use bgraph::{MiniGraph, ColorGradient};
//! use ratatui::style::Color;
//!
//! let data = vec![20.0, 35.0, 50.0, 80.0, 65.0, 40.0];
//! let gradient = ColorGradient::three_point(
//!     Color::Green,
//!     Color::Yellow,
//!     Color::Red,
//! );
//!
//! let mini = MiniGraph::new(&data)
//!     .y_range(0.0, 100.0)
//!     .gradient(gradient);
//!
//! // frame.render_widget(mini, area);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Widget;

use crate::functions::{get_braille_symbols, normalize_value, sanitize_value, BRAILLE_FILL_8X};
use crate::ColorGradient;

/// Single-row braille sparkline widget.
///
/// Each braille character encodes data values with configurable resolution:
/// - Standard mode: 2 values per char (prev→current), 5 levels each
/// - High-res mode: 1 value per char, 8 levels, consistent fill pattern
#[derive(Debug, Clone)]
pub struct MiniGraph<'a> {
    data: &'a [f32],
    y_range: (f32, f32),
    gradient: Option<ColorGradient>,
    style: Style,
    high_resolution: bool,
}

impl<'a> MiniGraph<'a> {
    /// Create a new mini-graph from a data slice.
    pub fn new(data: &'a [f32]) -> Self {
        Self {
            data,
            y_range: (0.0, 100.0),
            gradient: None,
            style: Style::default(),
            high_resolution: false,
        }
    }

    /// Set the Y-axis range for value mapping.
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.y_range = (min, max);
        self
    }

    /// Set the color gradient for per-character coloring.
    pub fn gradient(mut self, gradient: ColorGradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Set the fallback style (used when no gradient is set).
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Enable high-resolution mode (8 levels, 1 value per char).
    ///
    /// In high-res mode, each character shows a single value with 8-level
    /// precision and consistent vertical fill (no left/right asymmetry).
    pub fn high_resolution(mut self, enabled: bool) -> Self {
        self.high_resolution = enabled;
        self
    }

    /// Convert a value to a braille level (0-4 for standard, 0-8 for high-res).
    fn value_to_level(&self, value: f32, levels: usize) -> usize {
        let (min, max) = self.y_range;
        let range = max - min;
        if !range.is_finite() || range <= 0.0 || !value.is_finite() {
            return 0;
        }
        let normalized = ((value - min) / range).clamp(0.0, 1.0);
        ((normalized * levels as f32).round() as usize).min(levels)
    }
}

impl Widget for MiniGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.data.is_empty() {
            return;
        }

        let width = area.width as usize;
        let data_len = self.data.len();
        let gradient_table = self.gradient.as_ref().map(|g| g.precompute());

        if self.high_resolution {
            // High-res mode: 1 value per char, 8 levels, consistent fill
            for i in 0..width {
                let x = area.x + i as u16;

                let data_pos = if width > 1 {
                    i as f32 / (width - 1) as f32 * (data_len.saturating_sub(1)) as f32
                } else {
                    0.0
                };

                let idx = (data_pos as usize).min(data_len.saturating_sub(1));
                let value = sanitize_value(self.data.get(idx).copied().unwrap_or(0.0));
                let level = self.value_to_level(value, 8);

                let ch = BRAILLE_FILL_8X[level];

                let char_style = if let Some(ref gradient) = self.gradient {
                    let (min, max) = self.y_range;
                    if let Some(normalized) = normalize_value(value, min, max) {
                        let color = if let Some(table) = gradient_table.as_ref() {
                            let idx = (normalized * 100.0).round() as usize;
                            table[idx.min(100)]
                        } else {
                            gradient.get_color(normalized)
                        };
                        Style::default().fg(color)
                    } else {
                        self.style
                    }
                } else {
                    self.style
                };

                if let Some(cell) = buf.cell_mut((x, area.y)) {
                    cell.set_char(ch);
                    cell.set_style(char_style);
                }
            }
        } else {
            // Standard mode: 2 values per char (prev→current), 5 levels each
            let symbols = get_braille_symbols();

            for i in 0..width {
                let x = area.x + i as u16;

                let data_pos = if width > 1 {
                    i as f32 / (width - 1) as f32 * (data_len.saturating_sub(1)) as f32
                } else {
                    0.0
                };

                let curr_idx = (data_pos as usize).min(data_len.saturating_sub(1));
                let prev_idx = curr_idx.saturating_sub(1);

                let curr_value = sanitize_value(self.data.get(curr_idx).copied().unwrap_or(0.0));
                let prev_value = if curr_idx > 0 {
                    sanitize_value(self.data.get(prev_idx).copied().unwrap_or(curr_value))
                } else {
                    curr_value
                };

                let curr_level = self.value_to_level(curr_value, 4);
                let prev_level = self.value_to_level(prev_value, 4);

                let ch = symbols[prev_level][curr_level];

                let max_value = prev_value.max(curr_value);
                let char_style = if let Some(ref gradient) = self.gradient {
                    let (min, max) = self.y_range;
                    if let Some(normalized) = normalize_value(max_value, min, max) {
                        let color = if let Some(table) = gradient_table.as_ref() {
                            let idx = (normalized * 100.0).round() as usize;
                            table[idx.min(100)]
                        } else {
                            gradient.get_color(normalized)
                        };
                        Style::default().fg(color)
                    } else {
                        self.style
                    }
                } else {
                    self.style
                };

                if let Some(cell) = buf.cell_mut((x, area.y)) {
                    cell.set_char(ch);
                    cell.set_style(char_style);
                }
            }
        }
    }
}

// <FILE>src/classes/cls_mini_graph.rs</FILE> - <DESC>1-row braille sparkline widget</DESC>
// <VERS>END OF VERSION: 1.2.0</VERS>

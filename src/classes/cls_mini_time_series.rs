// <FILE>src/classes/cls_mini_time_series.rs</FILE> - <DESC>Stateful 1-row braille sparkline widget</DESC>
// <VERS>VERSION: 1.5.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Reuse shared braille tables and avoid per-frame allocations</CLOG>

//! Stateful single-row braille sparkline widget.
//!
//! Like [`MiniGraph`](super::MiniGraph) but with state management for
//! real-time data. Uses a ring buffer for O(1) updates.
//!
//! # Example
//!
//! ```rust
//! use bgraph::{MiniTimeSeries, MiniTimeSeriesState, ColorGradient};
//! use ratatui::style::Color;
//!
//! let mut state = MiniTimeSeriesState::with_range(50, 0.0, 100.0);
//!
//! // Push values over time
//! state.push(42.0);
//! state.push(65.0);
//!
//! let gradient = ColorGradient::three_point(
//!     Color::Green,
//!     Color::Yellow,
//!     Color::Red,
//! );
//!
//! let widget = MiniTimeSeries::new().gradient(gradient);
//! // frame.render_stateful_widget(widget, area, &mut state);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::StatefulWidget;

use super::MiniTimeSeriesState;
use crate::functions::{get_braille_symbols, normalize_value, sanitize_value, BRAILLE_FILL_8X};
use crate::ColorGradient;

/// Ghosted bottom dots shown for idle/zero values (btop-style).
const IDLE_CHAR: char = '\u{28C0}'; // ⣀ (bottom row dots)

/// Stateful single-row braille sparkline widget.
///
/// Renders data from [`MiniTimeSeriesState`] as a scrolling sparkline.
/// - Standard mode: 2 values per char (prev→current), 5 levels each
/// - High-res mode: 1 value per char, 8 levels, consistent fill pattern
/// - Idle values show ghosted bottom dots (btop-style)
#[derive(Debug, Clone)]
pub struct MiniTimeSeries {
    gradient: Option<ColorGradient>,
    style: Style,
    idle_style: Style,
    high_resolution: bool,
}

impl Default for MiniTimeSeries {
    fn default() -> Self {
        Self {
            gradient: None,
            style: Style::default(),
            idle_style: Style::default().fg(Color::Rgb(60, 60, 60)),
            high_resolution: false,
        }
    }
}

impl MiniTimeSeries {
    /// Create a new MiniTimeSeries widget.
    pub fn new() -> Self {
        Self::default()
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

    /// Set the style for idle/zero values (ghosted bottom dots).
    ///
    /// When a value is zero or very low, btop-style ghosted dots are shown
    /// using this style. Default is dim gray (RGB 60,60,60).
    pub fn idle_style(mut self, style: Style) -> Self {
        self.idle_style = style;
        self
    }

    /// Convert a value to a braille level.
    fn value_to_level(&self, value: f32, y_range: (f32, f32), levels: usize) -> usize {
        let (min, max) = y_range;
        let range = max - min;
        if !range.is_finite() || range <= 0.0 || !value.is_finite() {
            return 0;
        }
        let normalized = ((value - min) / range).clamp(0.0, 1.0);
        ((normalized * levels as f32).round() as usize).min(levels)
    }
}

impl StatefulWidget for MiniTimeSeries {
    type State = MiniTimeSeriesState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if area.width == 0 || area.height == 0 || state.is_empty() {
            return;
        }

        let width = area.width as usize;
        let y_range = state.y_range();
        let data_len = state.len();
        let gradient_table = self.gradient.as_ref().map(|g| g.precompute());

        // Right-align data: newest value at rightmost position
        // When buffer isn't full, show idle padding on the left
        let padding = width.saturating_sub(data_len);

        if self.high_resolution {
            // High-res mode: 1 value per char, 8 levels, consistent fill
            for i in 0..width {
                let x = area.x + i as u16;

                // Right-align: left positions show idle until buffer fills
                let value = if i < padding {
                    0.0 // Left padding - not enough data yet
                } else {
                    sanitize_value(state.get(i - padding).unwrap_or(0.0))
                };

                let level = self.value_to_level(value, y_range, 8);

                // Use ghosted dots for idle (level 0), otherwise normal fill
                let (ch, char_style) = if level == 0 {
                    (IDLE_CHAR, self.idle_style)
                } else {
                    let style = if let Some(ref gradient) = self.gradient {
                        let (min, max) = y_range;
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
                    (BRAILLE_FILL_8X[level], style)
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

                // Right-align: left positions show idle until buffer fills
                let (curr_value, prev_value) = if i < padding {
                    (0.0, 0.0) // Left padding - not enough data yet
                } else {
                    let data_idx = i - padding;
                    let curr = sanitize_value(state.get(data_idx).unwrap_or(0.0));
                    let prev = if data_idx > 0 {
                        sanitize_value(state.get(data_idx - 1).unwrap_or(curr))
                    } else {
                        curr
                    };
                    (curr, prev)
                };

                let curr_level = self.value_to_level(curr_value, y_range, 4);
                let prev_level = self.value_to_level(prev_value, y_range, 4);

                // Use ghosted dots for idle (both levels 0), otherwise normal
                let (ch, char_style) = if curr_level == 0 && prev_level == 0 {
                    (IDLE_CHAR, self.idle_style)
                } else {
                    let max_value = prev_value.max(curr_value);
                    let style = if let Some(ref gradient) = self.gradient {
                        let (min, max) = y_range;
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
                    (symbols[prev_level][curr_level], style)
                };

                if let Some(cell) = buf.cell_mut((x, area.y)) {
                    cell.set_char(ch);
                    cell.set_style(char_style);
                }
            }
        }
    }
}

// <FILE>src/classes/cls_mini_time_series.rs</FILE> - <DESC>Stateful 1-row braille sparkline widget</DESC>
// <VERS>END OF VERSION: 1.5.0</VERS>

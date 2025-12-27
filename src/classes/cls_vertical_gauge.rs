// <FILE>src/classes/cls_vertical_gauge.rs</FILE> - <DESC>Vertical percentage gauge widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Initial creation - vertical bar with position-based gradient</CLOG>

//! Vertical percentage gauge with gradient coloring.
//!
//! A single-column vertical bar that fills from bottom to top,
//! with per-row gradient coloring (bottom=dim, top=bright).
//!
//! # Example
//!
//! ```rust
//! use bgraph::{VerticalGauge, ColorGradient};
//! use ratatui::style::Color;
//!
//! let gradient = ColorGradient::three_point(
//!     Color::Rgb(89, 43, 38),   // Dark (bottom)
//!     Color::Rgb(217, 98, 109), // Mid
//!     Color::Rgb(255, 71, 105), // Bright (top)
//! );
//!
//! let gauge = VerticalGauge::new(75)  // 75% filled
//!     .gradient(gradient);
//!
//! // frame.render_widget(gauge, area);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

use crate::ColorGradient;

/// Vertical percentage gauge with position-based gradient.
///
/// Fills from bottom to top. Each row gets a color from the gradient
/// based on its vertical position (bottom=start, top=end of gradient).
#[derive(Debug, Clone)]
pub struct VerticalGauge {
    value: u8,
    gradient: Option<ColorGradient>,
    style: Style,
    background_style: Style,
    filled_char: char,
}

impl VerticalGauge {
    /// Create a new vertical gauge with the given percentage (0-100).
    pub fn new(value: u8) -> Self {
        Self {
            value: value.min(100),
            gradient: None,
            style: Style::default().fg(Color::White),
            background_style: Style::default().fg(Color::Rgb(60, 60, 60)),
            filled_char: '█',
        }
    }

    /// Set the color gradient (applied per-row by position).
    pub fn gradient(mut self, gradient: ColorGradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Set the fallback style (used when no gradient is set).
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Set the background style for unfilled portion.
    pub fn background_style(mut self, style: Style) -> Self {
        self.background_style = style;
        self
    }

    /// Set the character used for the gauge (default: '█').
    pub fn filled_char(mut self, c: char) -> Self {
        self.filled_char = c;
        self
    }
}

impl Widget for VerticalGauge {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let height = area.height as u32;
        // Calculate how many rows should be filled (from bottom)
        let filled_rows = (height * self.value as u32 / 100) as u16;

        // Render from bottom to top
        for row in 0..area.height {
            let y = area.y + area.height - 1 - row; // Start from bottom
            let is_filled = row < filled_rows;

            // Calculate color based on row position (0=bottom, height-1=top)
            let row_style = if is_filled {
                if let Some(ref gradient) = self.gradient {
                    // Position in gradient: bottom=0%, top=100%
                    let position = if area.height > 1 {
                        row as f32 / (area.height - 1) as f32
                    } else {
                        0.5
                    };
                    Style::default().fg(gradient.get_color(position))
                } else {
                    self.style
                }
            } else {
                self.background_style
            };

            // Render across the width
            for col in 0..area.width {
                let x = area.x + col;
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.set_char(self.filled_char);
                    cell.set_style(row_style);
                }
            }
        }
    }
}

// <FILE>src/classes/cls_vertical_gauge.rs</FILE> - <DESC>Vertical percentage gauge widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

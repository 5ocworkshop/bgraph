// <FILE>src/classes/cls_meter.rs</FILE> - <DESC>Horizontal percentage bar widget</DESC>
// <VERS>VERSION: 1.2.0</VERS>
// <WCTX>bgraph: btop-style meter widget</WCTX>
// <CLOG>Precompute gradients and fix empty_char doc</CLOG>

//! Horizontal percentage meter (bar graph) with gradient coloring.
//!
//! Inspired by btop's disk usage bars. Each character in the filled
//! portion gets its color from the gradient based on its position.
//!
//! # Example
//!
//! ```rust
//! use bgraph::{Meter, ColorGradient};
//! use ratatui::style::Color;
//!
//! let gradient = ColorGradient::three_point(
//!     Color::Green,
//!     Color::Yellow,
//!     Color::Red,
//! );
//!
//! let meter = Meter::new(75)  // 75% filled
//!     .gradient(gradient);
//!
//! // frame.render_widget(meter, area);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

use crate::ColorGradient;

/// Horizontal percentage meter with gradient coloring.
///
/// Each filled character gets color from the gradient based on its
/// relative position, creating a heat-map effect like btop's meters.
#[derive(Debug, Clone)]
pub struct Meter {
    value: u8,
    gradient: Option<ColorGradient>,
    style: Style,
    background_style: Style,
    filled_char: char,
    empty_char: char,
    show_percentage: bool,
}

impl Meter {
    /// Create a new meter with the given percentage value (0-100).
    pub fn new(value: u8) -> Self {
        Self {
            value: value.min(100),
            gradient: None,
            style: Style::default(),
            // btop uses a medium gray for the unfilled portion (same char, dimmer color)
            background_style: Style::default().fg(Color::Rgb(60, 60, 60)),
            filled_char: '■',
            empty_char: '■', // Same char as filled for solid bar appearance
            show_percentage: false,
        }
    }

    /// Set the color gradient for the filled portion.
    ///
    /// Each character's color is determined by its position in the bar,
    /// not the overall value. This creates the btop-style heat effect.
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

    /// Set the character used for filled portion (default: '■').
    pub fn filled_char(mut self, c: char) -> Self {
        self.filled_char = c;
        self
    }

    /// Set the character used for empty portion (default: '■').
    pub fn empty_char(mut self, c: char) -> Self {
        self.empty_char = c;
        self
    }

    /// Show percentage label at the end (e.g., "75%").
    pub fn show_percentage(mut self, show: bool) -> Self {
        self.show_percentage = show;
        self
    }
}

impl Widget for Meter {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        // Reserve space for percentage label if shown
        let label = if self.show_percentage {
            format!("{:3}%", self.value)
        } else {
            String::new()
        };
        let label_width = label.len() as u16;
        let bar_width = area.width.saturating_sub(label_width);

        if bar_width == 0 {
            return;
        }

        // Calculate filled width
        let filled = (bar_width as u32 * self.value as u32 / 100) as u16;

        let gradient_table = self.gradient.as_ref().map(|g| g.precompute());

        // Render filled portion with per-character gradient
        for i in 0..filled {
            let x = area.x + i;
            if x >= area.x + area.width {
                break;
            }

            let char_style = if let Some(ref gradient) = self.gradient {
                // Color based on position in bar (0-100%)
                let position = if bar_width > 1 {
                    (i as f32 / (bar_width - 1) as f32 * 100.0) as u8
                } else {
                    self.value
                };
                let normalized = position as f32 / 100.0;
                let color = if let Some(table) = gradient_table.as_ref() {
                    let idx = (normalized * 100.0).round() as usize;
                    table[idx.min(100)]
                } else {
                    gradient.get_color(normalized)
                };
                Style::default().fg(color)
            } else {
                self.style
            };

            if let Some(cell) = buf.cell_mut((x, area.y)) {
                cell.set_char(self.filled_char);
                cell.set_style(char_style);
            }
        }

        // Render empty portion
        for i in filled..bar_width {
            let x = area.x + i;
            if let Some(cell) = buf.cell_mut((x, area.y)) {
                cell.set_char(self.empty_char);
                cell.set_style(self.background_style);
            }
        }

        // Render percentage label
        if self.show_percentage && label_width > 0 {
            let label_x = area.x + bar_width;
            for (i, c) in label.chars().enumerate() {
                let x = label_x + i as u16;
                if x < area.x + area.width {
                    if let Some(cell) = buf.cell_mut((x, area.y)) {
                        cell.set_char(c);
                        cell.set_style(self.style);
                    }
                }
            }
        }
    }
}

// <FILE>src/classes/cls_meter.rs</FILE> - <DESC>Horizontal percentage bar widget</DESC>
// <VERS>END OF VERSION: 1.2.0</VERS>

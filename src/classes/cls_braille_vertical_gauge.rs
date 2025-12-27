// <FILE>src/classes/cls_braille_vertical_gauge.rs</FILE> - <DESC>Braille-based vertical gauge with 4x/8x resolution</DESC>
// <VERS>VERSION: 1.4.1</VERS>
// <WCTX>bgraph: code quality improvements</WCTX>
// <CLOG>Fixed clippy warnings: remove unnecessary u16 cast and use div_ceil()</CLOG>

//! Braille-based vertical gauge with 4x resolution.
//!
//! Uses Unicode braille characters to achieve 4 sub-levels per terminal cell,
//! providing smoother fill visualization than block characters.
//!
//! # Resolution Comparison
//!
//! | Widget | Resolution per cell |
//! |--------|---------------------|
//! | `VerticalGauge` (blocks) | 1 level |
//! | `BrailleVerticalGauge` | 4 levels |
//!
//! # Example
//!
//! ```rust
//! use bgraph::{BrailleVerticalGauge, ColorGradient};
//! use ratatui::style::Color;
//!
//! let gradient = ColorGradient::three_point(
//!     Color::Rgb(89, 43, 38),   // Dark (bottom)
//!     Color::Rgb(217, 98, 109), // Mid
//!     Color::Rgb(255, 71, 105), // Bright (top)
//! );
//!
//! let gauge = BrailleVerticalGauge::new(75)  // 75% filled
//!     .gradient(gradient);
//!
//! // frame.render_widget(gauge, area);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

use crate::functions::{BRAILLE_FILL_4X, BRAILLE_FILL_8X};
use crate::ColorGradient;

/// Braille-based vertical gauge with 4x or 8x resolution.
///
/// Fills from bottom to top using braille dot patterns.
/// - Standard mode: 4 sub-levels per cell (both columns filled together)
/// - High-res mode: 8 sub-levels per cell (right column fills first for half-steps)
#[derive(Debug, Clone)]
pub struct BrailleVerticalGauge {
    value: u8,
    gradient: Option<ColorGradient>,
    style: Style,
    background_style: Style,
    high_resolution: bool,
}

impl BrailleVerticalGauge {
    /// Create a new braille vertical gauge with the given percentage (0-100).
    pub fn new(value: u8) -> Self {
        Self {
            value: value.min(100),
            gradient: None,
            style: Style::default().fg(Color::White),
            background_style: Style::default().fg(Color::Rgb(60, 60, 60)),
            high_resolution: false,
        }
    }

    /// Enable high-resolution mode (8x instead of 4x).
    ///
    /// In high-res mode, half-steps use right-column-only patterns,
    /// giving 8 sub-levels per cell instead of 4.
    pub fn high_resolution(mut self, enabled: bool) -> Self {
        self.high_resolution = enabled;
        self
    }

    /// Set the color gradient (applied per-cell by position).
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
}

impl Widget for BrailleVerticalGauge {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let height = area.height as u32;
        // Determine resolution mode:
        // - high_resolution + width>=2: horizontal spread (8 levels via left/right cells)
        // - high_resolution + width==1: 8x patterns in single cell
        // - !high_resolution: 4x patterns
        let use_horizontal_spread = self.high_resolution && area.width >= 2;
        let use_8x_single = self.high_resolution && area.width == 1;
        let levels_per_row: u32 = if self.high_resolution { 8 } else { 4 };
        let total_sub_levels = height * levels_per_row;
        let filled_sub_levels = (total_sub_levels * self.value as u32 / 100) as u16;

        // Render from bottom to top
        for row in 0..area.height {
            let y = area.y + area.height - 1 - row; // Start from bottom

            // How many sub-levels are filled in this row?
            let sub_levels_below = row * levels_per_row as u16;
            let sub_in_row = if filled_sub_levels <= sub_levels_below {
                0
            } else if filled_sub_levels >= sub_levels_below + levels_per_row as u16 {
                levels_per_row as usize
            } else {
                (filled_sub_levels - sub_levels_below) as usize
            };

            // Calculate color based on row position (0=bottom, height-1=top)
            let cell_style = if sub_in_row > 0 {
                if let Some(ref gradient) = self.gradient {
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

            if use_horizontal_spread {
                // High-res with width>=2: spread across left/right cells
                // Even sub-levels: both cells same state
                // Odd sub-levels: right cell one step ahead
                let left_sub = sub_in_row / 2;
                let right_sub = sub_in_row.div_ceil(2);

                let left_char = BRAILLE_FILL_4X[left_sub.min(4)];
                let right_char = BRAILLE_FILL_4X[right_sub.min(4)];

                // Render in pairs across width
                for col in 0..area.width {
                    let x = area.x + col;
                    let is_right = col % 2 == 1;
                    let braille_char = if is_right { right_char } else { left_char };

                    if let Some(cell) = buf.cell_mut((x, y)) {
                        cell.set_char(braille_char);
                        cell.set_style(
                            if (is_right && right_sub > 0) || (!is_right && left_sub > 0) {
                                cell_style
                            } else {
                                self.background_style
                            },
                        );
                    }
                }
            } else if use_8x_single {
                // High-res with width==1: use 8x patterns in single cell
                let braille_char = BRAILLE_FILL_8X[sub_in_row.min(8)];
                let x = area.x;
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.set_char(braille_char);
                    cell.set_style(cell_style);
                }
            } else {
                // Standard 4x mode: same pattern across all columns
                let braille_char = BRAILLE_FILL_4X[sub_in_row.min(4)];

                for col in 0..area.width {
                    let x = area.x + col;
                    if let Some(cell) = buf.cell_mut((x, y)) {
                        cell.set_char(braille_char);
                        cell.set_style(cell_style);
                    }
                }
            }
        }
    }
}

// <FILE>src/classes/cls_braille_vertical_gauge.rs</FILE> - <DESC>Braille-based vertical gauge with 4x resolution</DESC>
// <VERS>END OF VERSION: 1.4.1</VERS>

// <FILE>src/functions/fnc_render_braille.rs</FILE> - <DESC>Braille rendering function for Graph</DESC>
// <VERS>VERSION: 1.4.0</VERS>
// <WCTX>bgraph OFPF refactor: Robust rendering</WCTX>
// <CLOG>Added safe sampling, normalization guards, and zero-line optimization</CLOG>

use crate::classes::ColorGradient;
use crate::functions::{
    get_braille_symbols, get_braille_symbols_inverted, normalize_value, sample_f32,
};
use crate::traits::DataSource;
use crate::types::GradientMode;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

/// Render graph using Braille characters (btop-style filled area)
#[allow(clippy::too_many_arguments)]
pub fn render_braille(
    area: Rect,
    buf: &mut Buffer,
    data: &dyn DataSource,
    x_range: (f32, f32),
    y_range: (f32, f32),
    style: Style,
    gradient: &Option<ColorGradient>,
    gradient_mode: GradientMode,
    show_zero_line: bool,
    zero_line_style: Style,
    value_to_level: impl Fn(f32, u16, u16) -> usize,
    invert_y: bool,
) {
    let (x_start, x_end) = x_range;
    let x_range_val = x_end - x_start;
    let symbols = if invert_y {
        get_braille_symbols_inverted()
    } else {
        get_braille_symbols()
    };

    let gradient_table = gradient.as_ref().map(|g| g.precompute());

    // Sample data for each horizontal position
    let mut values: Vec<f32> = Vec::with_capacity(area.width as usize);
    let width = area.width.max(1);
    let denom = if width > 1 { (width - 1) as f32 } else { 1.0 };
    for x in 0..area.width {
        let x_val = x_start + (x as f32 / denom) * x_range_val;
        values.push(sample_f32(data, x_val));
    }

    // Render each cell
    for cell_y in 0..area.height {
        let mut prev_level: Option<usize> = None;

        // For position mode, calculate row color once (btop-style)
        // Top row = 100% (hot), bottom row = 0% (cool)
        let row_color = if let Some(ref gradient) = gradient {
            if gradient_mode == GradientMode::Position {
                let row_normalized = if area.height > 1 {
                    1.0 - (cell_y as f32 / (area.height - 1) as f32)
                } else {
                    1.0
                };
                if let Some(table) = gradient_table.as_ref() {
                    let idx = (row_normalized * 100.0).round() as usize;
                    Some(table[idx.min(100)])
                } else {
                    Some(gradient.get_color(row_normalized))
                }
            } else {
                None
            }
        } else {
            None
        };

        for cell_x in 0..area.width {
            let current_value = values[cell_x as usize];
            let current_level = value_to_level(current_value, area.height, cell_y);

            let prev = prev_level.unwrap_or(current_level);
            let ch = symbols[prev][current_level];

            if ch != ' ' {
                let cell = buf.cell_mut((area.x + cell_x, area.y + cell_y));
                if let Some(cell) = cell {
                    cell.set_char(ch);

                    // Apply color based on gradient mode
                    let cell_style = if let Some(color) = row_color {
                        // Position mode: entire row gets same color
                        Style::default().fg(color)
                    } else if let Some(ref gradient) = gradient {
                        // Value mode: color based on data value
                        let (min, max) = y_range;
                        if let Some(normalized) = normalize_value(current_value, min, max) {
                            let color = if let Some(table) = gradient_table.as_ref() {
                                let idx = (normalized * 100.0).round() as usize;
                                table[idx.min(100)]
                            } else {
                                gradient.get_color(normalized)
                            };
                            Style::default().fg(color)
                        } else {
                            style
                        }
                    } else {
                        style
                    };

                    cell.set_style(cell_style);
                }
            }

            prev_level = Some(current_level);
        }
    }

    // Draw zero line if enabled
    if show_zero_line {
        let zero_row = (0..area.height).find(|&cell_y| {
            let cell_level = value_to_level(0.0, area.height, cell_y);
            cell_level > 0 && cell_level < 4
        });

        if let Some(cell_y) = zero_row {
            for cell_x in 0..area.width {
                let cell = buf.cell_mut((area.x + cell_x, area.y + cell_y));
                if let Some(cell) = cell {
                    if cell.symbol() == " " {
                        cell.set_char('─');
                        cell.set_style(zero_line_style);
                    }
                }
            }
        }
    }
}

// <FILE>src/functions/fnc_render_braille.rs</FILE> - <DESC>Braille rendering function for Graph</DESC>
// <VERS>END OF VERSION: 1.4.0</VERS>

// <FILE>src/functions/fnc_render_block.rs</FILE> - <DESC>Block character rendering function for Graph</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph OFPF refactor: Function extraction</WCTX>
// <CLOG>Use safe sampling to avoid panics and non-finite values</CLOG>

use crate::functions::sample_f32;
use crate::traits::DataSource;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

/// Render graph using simple block characters (fallback mode)
#[allow(clippy::too_many_arguments)]
pub fn render_block(
    area: Rect,
    buf: &mut Buffer,
    data: &dyn DataSource,
    _x_range: (f32, f32),
    style: Style,
    wave_char: char,
    show_zero_line: bool,
    zero_line_style: Style,
    value_to_y: impl Fn(f32, u16) -> u16,
    x_to_value: impl Fn(u16, u16) -> f32,
) {
    // Draw zero line if enabled
    if show_zero_line {
        let zero_y = value_to_y(0.0, area.height);
        if zero_y < area.height {
            for x in 0..area.width {
                let cell = buf.cell_mut((area.x + x, area.y + zero_y));
                if let Some(cell) = cell {
                    cell.set_char('─');
                    cell.set_style(zero_line_style);
                }
            }
        }
    }

    // Draw waveform
    let mut prev_y: Option<u16> = None;

    for x in 0..area.width {
        let x_val = x_to_value(x, area.width);
        let value = sample_f32(data, x_val);
        let y = value_to_y(value, area.height);

        if let Some(py) = prev_y {
            let (y_start, y_end) = if py < y { (py, y) } else { (y, py) };
            for draw_y in y_start..=y_end {
                if draw_y < area.height {
                    let cell = buf.cell_mut((area.x + x, area.y + draw_y));
                    if let Some(cell) = cell {
                        cell.set_char(wave_char);
                        cell.set_style(style);
                    }
                }
            }
        } else if y < area.height {
            let cell = buf.cell_mut((area.x + x, area.y + y));
            if let Some(cell) = cell {
                cell.set_char(wave_char);
                cell.set_style(style);
            }
        }

        prev_y = Some(y);
    }
}

// <FILE>src/functions/fnc_render_block.rs</FILE> - <DESC>Block character rendering function for Graph</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

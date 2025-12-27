// <FILE>examples/demo/render/fnc_render_debug_fill.rs</FILE> - <DESC>Debug fill rendering</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Debug fill rendering for graph area alignment verification.

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Render braille at 100% fill to verify graph area alignment.
///
/// Uses full braille block (all 8 dots lit) to show exact graph boundaries.
pub fn render_debug_fill(f: &mut Frame, area: Rect, color: Color) {
    let fill = "⣿".repeat(area.width as usize);
    for row in 0..area.height {
        let line = Paragraph::new(fill.clone()).style(Style::default().fg(color));
        f.render_widget(line, Rect::new(area.x, area.y + row, area.width, 1));
    }
}

// <FILE>examples/demo/render/fnc_render_debug_fill.rs</FILE> - <DESC>Debug fill rendering</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

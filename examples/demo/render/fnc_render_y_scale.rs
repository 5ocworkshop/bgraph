// <FILE>examples/demo/render/fnc_render_y_scale.rs</FILE> - <DESC>Y-axis scale rendering</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Y-axis scale label rendering.

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Render Y-axis scale labels aligned with the graph area.
///
/// * `label_x` - X position for labels (typically inner_area.x)
/// * `graph_area` - The actual graph render area (for Y positioning)
/// * `top`, `mid`, `bot` - Label strings for top, middle, bottom
pub fn render_y_scale_aligned(
    f: &mut Frame,
    label_x: u16,
    graph_area: Rect,
    top: &str,
    mid: &str,
    bot: &str,
) {
    render_y_scale_colored(f, label_x, graph_area, top, mid, bot, Color::DarkGray);
}

/// Render Y-axis scale labels with custom color.
pub fn render_y_scale_colored(
    f: &mut Frame,
    label_x: u16,
    graph_area: Rect,
    top: &str,
    mid: &str,
    bot: &str,
    color: Color,
) {
    let style = Style::default().fg(color);

    f.render_widget(
        Paragraph::new(top).style(style),
        Rect::new(label_x, graph_area.y, 4, 1),
    );

    if graph_area.height > 2 {
        f.render_widget(
            Paragraph::new(mid).style(style),
            Rect::new(label_x, graph_area.y + graph_area.height / 2, 4, 1),
        );
    }

    if graph_area.height > 1 {
        f.render_widget(
            Paragraph::new(bot).style(style),
            Rect::new(label_x, graph_area.y + graph_area.height - 1, 4, 1),
        );
    }
}

// <FILE>examples/demo/render/fnc_render_y_scale.rs</FILE> - <DESC>Y-axis scale rendering</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

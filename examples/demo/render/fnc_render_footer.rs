// <FILE>examples/demo/render/fnc_render_footer.rs</FILE> - <DESC>Footer bar rendering</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added "All data simulated" disclaimer</CLOG>

//! Footer bar rendering with keyboard controls.

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Render the footer bar with keyboard controls.
pub fn render_footer(f: &mut Frame, area: Rect, debug_fill: bool) {
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" ←/→", Style::default().fg(Color::Yellow)),
        Span::styled(":navigate ", Style::default().fg(Color::DarkGray)),
        Span::styled("A", Style::default().fg(Color::Yellow)),
        Span::styled(":auto ", Style::default().fg(Color::DarkGray)),
        Span::styled("Space", Style::default().fg(Color::Yellow)),
        Span::styled(":pause ", Style::default().fg(Color::DarkGray)),
        Span::styled("D", Style::default().fg(Color::Yellow)),
        Span::styled(":debug ", Style::default().fg(Color::DarkGray)),
        Span::styled("Q", Style::default().fg(Color::Yellow)),
        Span::styled(":quit ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            if debug_fill { "│ DEBUG " } else { "" },
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "│ All data simulated for demo purposes",
            Style::default().fg(Color::DarkGray),
        ),
    ]));

    f.render_widget(footer, area);
}

// <FILE>examples/demo/render/fnc_render_footer.rs</FILE> - <DESC>Footer bar rendering</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

// <FILE>examples/demo/render/fnc_render_header.rs</FILE> - <DESC>Header bar rendering</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Header bar rendering with panel indicators and status.

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Panel names for the carousel.
pub const PANEL_NAMES: [&str; 9] = [
    "CPU ▤", "CPU ≡", "Net ─", "Net │", "Net ↕", "Mem", "CPU 🔥", "Mem 🔥", "Compare",
];

/// Render the header bar with panel indicators and status.
pub fn render_header(
    f: &mut Frame,
    area: Rect,
    current_panel: usize,
    elapsed: f32,
    paused: bool,
    auto_cycle: bool,
) {
    let indicators: Vec<Span> = (0..9)
        .map(|i| {
            if i == current_panel {
                Span::styled(
                    format!(" {} ", PANEL_NAMES[i]),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(
                    format!(" {} ", PANEL_NAMES[i]),
                    Style::default().fg(Color::DarkGray),
                )
            }
        })
        .collect();

    let mut spans = vec![
        Span::styled(
            " bgraph ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("(inspired by btop) ", Style::default().fg(Color::DarkGray)),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
    ];

    spans.extend(indicators);

    spans.extend(vec![
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(" {:.0}s ", elapsed),
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled(
            if paused { "│ PAUSED " } else { "" },
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            if auto_cycle {
                "│ Auto:ON "
            } else {
                "│ Auto:OFF "
            },
            Style::default().fg(if auto_cycle {
                Color::Green
            } else {
                Color::Cyan
            }),
        ),
    ]);

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

// <FILE>examples/demo/render/fnc_render_header.rs</FILE> - <DESC>Header bar rendering</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>examples/demo/panels/fnc_render_net_vertical.rs</FILE> - <DESC>Network vertical split panel</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Panel 3: Network with DualTimeSeries (vertical split: top / bottom).

use bgraph::{DualTimeSeries, SplitDirection};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, RX_COLOR, TX_COLOR};
use crate::layout::{inner_area, with_scale_margin};
use crate::render::{render_debug_fill, render_y_scale_colored};

/// Render the network vertical split panel.
pub fn render(
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    debug_fill: bool,
) {
    let title = Line::from(vec![
        Span::styled(
            " Network ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("(Mbps) ", Style::default().fg(Color::DarkGray)),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled("↓ RX ", Style::default().fg(RX_COLOR)),
        Span::styled(
            format!("{:4.0}", sim.rx_value),
            Style::default().fg(Color::White),
        ),
        Span::styled(" │ ", Style::default().fg(Color::DarkGray)),
        Span::styled("↑ TX ", Style::default().fg(TX_COLOR)),
        Span::styled(
            format!("{:4.0}", sim.tx_value),
            Style::default().fg(Color::White),
        ),
        Span::styled(" │ ", Style::default().fg(Color::DarkGray)),
        Span::styled("GradientMode::Value ", Style::default().fg(Color::DarkGray)),
        Span::styled("(vertical split)", Style::default().fg(Color::DarkGray)),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let widget = DualTimeSeries::new()
        .left_style(Style::default().fg(Color::Cyan))
        .right_style(Style::default().fg(Color::Magenta))
        .left_gradient(gradients.rx.clone())
        .right_gradient(gradients.tx.clone())
        .split_direction(SplitDirection::Vertical)
        .split_ratio(0.5);

    f.render_widget(block, area);
    let inner = inner_area(area);
    let graph_area = with_scale_margin(inner);

    // Split into top/bottom halves matching DualTimeSeries split
    let top_height = graph_area.height / 2;
    let bottom_height = graph_area.height - top_height;
    let top_area = Rect::new(graph_area.x, graph_area.y, graph_area.width, top_height);
    let bottom_area = Rect::new(
        graph_area.x,
        graph_area.y + top_height,
        graph_area.width,
        bottom_height,
    );

    // RX scale (top)
    render_y_scale_colored(f, inner.x, top_area, "100", "50", "0", RX_COLOR);

    // TX scale (bottom)
    render_y_scale_colored(f, inner.x, bottom_area, "100", "50", "0", TX_COLOR);

    // RX/TX labels on right side
    let rx_label = Paragraph::new("RX").style(Style::default().fg(RX_COLOR));
    let tx_label = Paragraph::new("TX").style(Style::default().fg(TX_COLOR));
    f.render_widget(
        rx_label,
        Rect::new(
            top_area.x + top_area.width.saturating_sub(2),
            top_area.y,
            2,
            1,
        ),
    );
    f.render_widget(
        tx_label,
        Rect::new(
            bottom_area.x + bottom_area.width.saturating_sub(2),
            bottom_area.y,
            2,
            1,
        ),
    );

    if debug_fill {
        render_debug_fill(f, graph_area, Color::Cyan);
    } else {
        f.render_stateful_widget(widget, graph_area, &mut sim.network);
    }
}

// <FILE>examples/demo/panels/fnc_render_net_vertical.rs</FILE> - <DESC>Network vertical split panel</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>examples/demo/panels/fnc_render_net_horizontal.rs</FILE> - <DESC>Network horizontal split panel</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Panel 2: Network with DualTimeSeries (horizontal split: left | right).

use bgraph::{snap_graph_area, DualTimeSeries, SplitDirection};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, RX_COLOR, TX_COLOR};
use crate::layout::{inner_area, shrink_bottom, with_scale_margin};
use crate::render::{render_debug_fill, render_y_scale_aligned};

/// Render the network horizontal split panel.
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
        Span::styled("(horizontal split)", Style::default().fg(Color::DarkGray)),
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
        .split_direction(SplitDirection::Horizontal)
        .split_ratio(0.5);

    f.render_widget(block, area);
    let inner = inner_area(area);
    let graph_area = snap_graph_area(with_scale_margin(shrink_bottom(inner, 1)));
    render_y_scale_aligned(f, inner.x, graph_area, "100", "50", "0");

    // RX/TX labels centered in each half
    let half_width = graph_area.width / 2;
    let rx_label = Paragraph::new("── RX ──").style(Style::default().fg(Color::DarkGray));
    let tx_label = Paragraph::new("── TX ──").style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        rx_label,
        Rect::new(
            graph_area.x + half_width / 2 - 4,
            inner.y + inner.height - 1,
            8,
            1,
        ),
    );
    f.render_widget(
        tx_label,
        Rect::new(
            graph_area.x + half_width + half_width / 2 - 4,
            inner.y + inner.height - 1,
            8,
            1,
        ),
    );

    if debug_fill {
        render_debug_fill(f, graph_area, Color::Cyan);
    } else {
        f.render_stateful_widget(widget, graph_area, &mut sim.network);
    }
}

// <FILE>examples/demo/panels/fnc_render_net_horizontal.rs</FILE> - <DESC>Network horizontal split panel</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

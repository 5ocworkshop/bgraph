// <FILE>examples/demo/panels/fnc_render_net_mirrored.rs</FILE> - <DESC>Network mirrored panel</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Panel 4: Network with mirrored RX↑/TX↓ using Position gradient mode.

use bgraph::{GradientMode, Graph};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, RX_COLOR, TX_COLOR};
use crate::layout::{inner_area, with_scale_margin};

/// Render the network mirrored panel.
pub fn render(
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    _debug_fill: bool,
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
        Span::styled("↑ RX ", Style::default().fg(RX_COLOR)),
        Span::styled(
            format!("{:4.0}", sim.rx_value),
            Style::default().fg(Color::White),
        ),
        Span::styled(" │ ", Style::default().fg(Color::DarkGray)),
        Span::styled("↓ TX ", Style::default().fg(TX_COLOR)),
        Span::styled(
            format!("{:4.0}", sim.tx_value),
            Style::default().fg(Color::White),
        ),
        Span::styled(" │ ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            "GradientMode::Position ",
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled("(mirrored) ", Style::default().fg(Color::DarkGray)),
        Span::styled("■", Style::default().fg(Color::Rgb(80, 140, 200))),
        Span::styled("■", Style::default().fg(Color::Rgb(255, 180, 80))),
        Span::styled("■", Style::default().fg(Color::Rgb(255, 80, 80))),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    f.render_widget(block, area);
    let panel_inner = inner_area(area);

    // Split into top (RX) and bottom (TX) halves
    let halves = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(panel_inner);

    // RX (top half): Position gradient mode (btop-style)
    let rx_area = with_scale_margin(halves[0]);
    let rx_graph = Graph::new(&sim.rx_series)
        .x_range(0.0, 1.0)
        .y_range(0.0, 100.0)
        .gradient(gradients.btop.clone())
        .gradient_mode(GradientMode::Position);
    f.render_widget(rx_graph, rx_area);

    // TX (bottom half): inverted fill with inverted Position gradient
    let tx_area = with_scale_margin(halves[1]);
    let tx_graph = Graph::new(&sim.tx_series)
        .x_range(0.0, 1.0)
        .y_range(0.0, 100.0)
        .gradient(gradients.btop_inverted.clone())
        .gradient_mode(GradientMode::Position)
        .invert_y(true);
    f.render_widget(tx_graph, tx_area);

    // Scale labels: RX grows up (100 at top, 0 at bottom)
    f.render_widget(
        Paragraph::new("100").style(Style::default().fg(RX_COLOR)),
        Rect::new(panel_inner.x, halves[0].y, 3, 1),
    );
    if halves[0].height > 2 {
        f.render_widget(
            Paragraph::new(" 50").style(Style::default().fg(RX_COLOR)),
            Rect::new(panel_inner.x, halves[0].y + halves[0].height / 2, 3, 1),
        );
    }

    // Shared zero line at center
    let zero_y = halves[0].y + halves[0].height - 1;
    f.render_widget(
        Paragraph::new(" 0 ").style(Style::default().fg(Color::White)),
        Rect::new(panel_inner.x, zero_y, 3, 1),
    );
    let line_width = rx_area.width as usize;
    f.render_widget(
        Paragraph::new("─".repeat(line_width)).style(Style::default().fg(Color::DarkGray)),
        Rect::new(rx_area.x, zero_y, rx_area.width, 1),
    );

    // Scale labels: TX grows down (0 at top, 100 at bottom)
    if halves[1].height > 2 {
        f.render_widget(
            Paragraph::new(" 50").style(Style::default().fg(TX_COLOR)),
            Rect::new(panel_inner.x, halves[1].y + halves[1].height / 2, 3, 1),
        );
    }
    f.render_widget(
        Paragraph::new("100").style(Style::default().fg(TX_COLOR)),
        Rect::new(panel_inner.x, halves[1].y + halves[1].height - 1, 3, 1),
    );

    // RX/TX labels
    f.render_widget(
        Paragraph::new("RX ↑").style(Style::default().fg(RX_COLOR)),
        Rect::new(rx_area.x + rx_area.width - 4, halves[0].y, 4, 1),
    );
    f.render_widget(
        Paragraph::new("TX ↓").style(Style::default().fg(TX_COLOR)),
        Rect::new(
            tx_area.x + tx_area.width - 4,
            halves[1].y + halves[1].height - 1,
            4,
            1,
        ),
    );
}

// <FILE>examples/demo/panels/fnc_render_net_mirrored.rs</FILE> - <DESC>Network mirrored panel</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

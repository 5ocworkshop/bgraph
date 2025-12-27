// <FILE>examples/demo/panels/fnc_render_cpu_stacked.rs</FILE> - <DESC>CPU stacked panel renderer</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Panel 1: CPU Usage with 4 stacked individual cores.

use bgraph::TimeSeries;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, CORE_COLORS};
use crate::layout::{inner_area, with_scale_margin};
use crate::render::render_debug_fill;

/// Render the CPU stacked panel.
pub fn render(
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    debug_fill: bool,
) {
    let title = Line::from(vec![
        Span::styled(
            " CPU Usage ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled("C0:", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{:3.0}%", sim.cpu_values[0]),
            Style::default().fg(CORE_COLORS[0]),
        ),
        Span::styled(" C1:", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{:3.0}%", sim.cpu_values[1]),
            Style::default().fg(CORE_COLORS[1]),
        ),
        Span::styled(" C2:", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{:3.0}%", sim.cpu_values[2]),
            Style::default().fg(CORE_COLORS[2]),
        ),
        Span::styled(" C3:", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{:3.0}%", sim.cpu_values[3]),
            Style::default().fg(CORE_COLORS[3]),
        ),
        Span::styled(" │ ", Style::default().fg(Color::DarkGray)),
        Span::styled("GradientMode::Value ", Style::default().fg(Color::DarkGray)),
        Span::styled("(stacked cores)", Style::default().fg(Color::DarkGray)),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    f.render_widget(block, area);
    let panel_inner = inner_area(area);

    let core_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
        ])
        .split(panel_inner);

    for i in 0..4 {
        let widget = TimeSeries::new()
            .style(Style::default().fg(CORE_COLORS[i]))
            .gradient(gradients.core[i].clone());

        let row_area = with_scale_margin(core_rows[i]);

        // Label on the left
        let label = Paragraph::new(format!("C{}", i)).style(Style::default().fg(CORE_COLORS[i]));
        f.render_widget(label, Rect::new(core_rows[i].x, core_rows[i].y, 2, 1));

        if debug_fill {
            render_debug_fill(f, row_area, CORE_COLORS[i]);
        } else {
            f.render_stateful_widget(widget, row_area, &mut sim.cpu_cores[i]);
        }
    }
}

// <FILE>examples/demo/panels/fnc_render_cpu_stacked.rs</FILE> - <DESC>CPU stacked panel renderer</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

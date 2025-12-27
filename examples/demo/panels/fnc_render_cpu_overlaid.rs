// <FILE>examples/demo/panels/fnc_render_cpu_overlaid.rs</FILE> - <DESC>CPU overlaid panel renderer</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Panel 0: CPU Usage with MultiTimeSeries (overlaid cores).

use bgraph::{snap_graph_area, LegendPosition, MultiTimeSeries};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, CORE_COLORS};
use crate::layout::{inner_area, with_scale_margin};
use crate::render::{render_debug_fill, render_y_scale_aligned};

/// Render the CPU overlaid panel.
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
        Span::styled("(per-core colors)", Style::default().fg(Color::DarkGray)),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let widget = MultiTimeSeries::new()
        .styles(vec![
            Style::default().fg(Color::Red),
            Style::default().fg(Color::Green),
            Style::default().fg(Color::Cyan),
            Style::default().fg(Color::Yellow),
        ])
        .gradient(0, gradients.core[0].clone())
        .gradient(1, gradients.core[1].clone())
        .gradient(2, gradients.core[2].clone())
        .gradient(3, gradients.core[3].clone())
        .show_legend(true)
        .legend_position(LegendPosition::TopRight);

    f.render_widget(block, area);
    let inner = inner_area(area);
    let graph_area = snap_graph_area(with_scale_margin(inner));
    render_y_scale_aligned(f, inner.x, graph_area, "100%", "50%", "0%");

    if debug_fill {
        render_debug_fill(f, graph_area, Color::Red);
    } else {
        f.render_stateful_widget(widget, graph_area, &mut sim.cpu);
    }
}

// <FILE>examples/demo/panels/fnc_render_cpu_overlaid.rs</FILE> - <DESC>CPU overlaid panel renderer</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

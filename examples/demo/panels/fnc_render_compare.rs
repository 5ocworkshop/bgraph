// <FILE>examples/demo/panels/fnc_render_compare.rs</FILE> - <DESC>Compare gradient modes panel</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial creation with distinct gradient colors for clear comparison</CLOG>

//! Panel 8: Compare Value vs Position gradient modes side-by-side.
//!
//! Uses distinct color schemes to highlight the difference:
//! - Value mode: cyan → green → magenta (color based on data value)
//! - Position mode: blue → orange → red (color based on row Y position)

use bgraph::{ColorGradient, GradientMode, Graph};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::Gradients;
use crate::layout::inner_area;

/// Render the gradient mode comparison panel.
pub fn render(
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    _debug_fill: bool,
) {
    let title = Line::from(vec![
        Span::styled(
            " Gradient Mode Comparison ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            "Same data, different coloring modes",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    f.render_widget(block, area);
    let panel_inner = inner_area(area);

    // Split into left (Value) and right (Position) halves
    let halves = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(panel_inner);

    // Value mode gradient: use distinct cyan → green → magenta palette
    // This makes it obvious when color changes based on VALUE (vertical bands)
    let value_gradient = ColorGradient::new()
        .add_stop(0.0, Color::Rgb(60, 180, 180)) // Cyan (low values)
        .add_stop(0.5, Color::Rgb(100, 220, 100)) // Green (mid values)
        .add_stop(1.0, Color::Rgb(220, 100, 220)); // Magenta (high values)

    // Left half: Value mode
    let left_area = halves[0];
    let value_graph = Graph::new(&sim.cpu_cores[0])
        .x_range(0.0, 1.0)
        .y_range(0.0, 100.0)
        .gradient(value_gradient)
        .gradient_mode(GradientMode::Value);

    let value_area = Rect::new(
        left_area.x + 5,
        left_area.y + 1,
        left_area.width.saturating_sub(6),
        left_area.height.saturating_sub(2),
    );
    f.render_widget(value_graph, value_area);

    // Value mode label
    f.render_widget(
        Paragraph::new("GradientMode::Value").style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Rect::new(left_area.x + 5, left_area.y, 20, 1),
    );

    // Value mode scale (single color per Y height)
    f.render_widget(
        Paragraph::new("100%").style(Style::default().fg(Color::Rgb(220, 100, 220))),
        Rect::new(left_area.x, left_area.y + 1, 4, 1),
    );
    f.render_widget(
        Paragraph::new(" 50%").style(Style::default().fg(Color::Rgb(100, 220, 100))),
        Rect::new(left_area.x, left_area.y + 1 + value_area.height / 2, 4, 1),
    );
    f.render_widget(
        Paragraph::new("  0%").style(Style::default().fg(Color::Rgb(60, 180, 180))),
        Rect::new(left_area.x, left_area.y + value_area.height, 4, 1),
    );

    // Value mode description
    f.render_widget(
        Paragraph::new("Color = data value").style(Style::default().fg(Color::DarkGray)),
        Rect::new(left_area.x + 5, left_area.y + left_area.height - 1, 20, 1),
    );

    // Right half: Position mode (btop-style gradient)
    let right_area = halves[1];
    let position_graph = Graph::new(&sim.cpu_cores[0])
        .x_range(0.0, 1.0)
        .y_range(0.0, 100.0)
        .gradient(gradients.btop.clone())
        .gradient_mode(GradientMode::Position);

    let position_area = Rect::new(
        right_area.x + 5,
        right_area.y + 1,
        right_area.width.saturating_sub(6),
        right_area.height.saturating_sub(2),
    );
    f.render_widget(position_graph, position_area);

    // Position mode label
    f.render_widget(
        Paragraph::new("GradientMode::Position").style(
            Style::default()
                .fg(Color::Rgb(255, 180, 80))
                .add_modifier(Modifier::BOLD),
        ),
        Rect::new(right_area.x + 5, right_area.y, 24, 1),
    );

    // Position mode scale (color by row position, not value)
    f.render_widget(
        Paragraph::new("100%").style(Style::default().fg(Color::Rgb(255, 80, 80))),
        Rect::new(right_area.x, right_area.y + 1, 4, 1),
    );
    f.render_widget(
        Paragraph::new(" 50%").style(Style::default().fg(Color::Rgb(255, 180, 80))),
        Rect::new(
            right_area.x,
            right_area.y + 1 + position_area.height / 2,
            4,
            1,
        ),
    );
    f.render_widget(
        Paragraph::new("  0%").style(Style::default().fg(Color::Rgb(80, 140, 200))),
        Rect::new(right_area.x, right_area.y + position_area.height, 4, 1),
    );

    // Position mode description
    f.render_widget(
        Paragraph::new("Color = row position").style(Style::default().fg(Color::DarkGray)),
        Rect::new(
            right_area.x + 5,
            right_area.y + right_area.height - 1,
            20,
            1,
        ),
    );
}

// <FILE>examples/demo/panels/fnc_render_compare.rs</FILE> - <DESC>Compare gradient modes panel</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

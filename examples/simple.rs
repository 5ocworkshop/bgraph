// <FILE>examples/simple.rs</FILE> - <DESC>Simple bgraph demo with sine wave</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph crate creation: Basic example</WCTX>
// <CLOG>Simple sine wave demonstration</CLOG>

//! Simple bgraph example showing a sine wave

use bgraph::{DataSource, Graph};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders},
    Terminal,
};
use std::io;

struct SineWave {
    frequency: f32,
}

impl DataSource for SineWave {
    fn sample(&self, x: f32) -> f32 {
        (x * self.frequency * 2.0 * std::f32::consts::PI).sin()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut time = 0.0_f32;
    let mut paused = false;

    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(100)])
                .split(f.area());

            let sine = SineWave { frequency: 2.0 };
            let graph = Graph::new(&sine)
                .x_range(time, time + 4.0)
                .y_range(-1.5, 1.5)
                .style(Style::default().fg(Color::Cyan));

            let block = Block::default()
                .title(format!(
                    "Sine Wave {} | Press 'q' to quit, Space to pause",
                    if paused { "[PAUSED]" } else { "" }
                ))
                .borders(Borders::ALL);

            f.render_widget(block, chunks[0]);
            f.render_widget(graph, chunks[0].inner(ratatui::layout::Margin::new(1, 1)));
        })?;

        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(' ') => paused = !paused,
                    _ => {}
                }
            }
        }

        if !paused {
            time += 0.016;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

// <FILE>examples/simple.rs</FILE> - <DESC>Simple bgraph demo with sine wave</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>examples/demo/main.rs</FILE> - <DESC>Demo orchestrator</DESC>
// <VERS>VERSION: 1.8.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>btop is now panel 3 (4th in cycle)</CLOG>

//! Comprehensive bgraph demo showcasing all v0.2.0 features.
//!
//! Run with: `cargo run --example demo`
//!
//! Features demonstrated:
//! - MultiTimeSeries with per-core gradients
//! - DualTimeSeries with horizontal/vertical splits
//! - TimeSeries with Value and Position gradient modes
//! - Mirrored graphs with inverted Y-axis
//! - Side-by-side gradient mode comparison

mod cls_simulation;
mod fnc_random_range;
mod gradients;
mod layout;
mod panels;
mod render;

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    Terminal,
};
use std::io::{self, Write};
use std::panic;
use std::time::Instant;

use cls_simulation::Simulation;
use gradients::Gradients;
use render::{render_footer, render_header};

/// Restore terminal to normal state.
fn cleanup_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
    let _ = io::stdout().flush();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Install panic hook to restore terminal on panic
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        cleanup_terminal();
        original_hook(panic_info);
    }));

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // State initialization
    let mut sim = Simulation::new(80);
    let gradients = Gradients::new();
    let mut paused = false;
    let mut debug_fill = false;
    let mut current_panel: usize = 0;
    let mut auto_cycle = true;
    let mut last_cycle = Instant::now();
    let cycle_interval = std::time::Duration::from_secs(5);
    let start_time = Instant::now();
    let mut last_btop_update = Instant::now();
    let btop_interval = std::time::Duration::from_millis(300);

    // Main event loop
    loop {
        if !paused {
            sim.update();
            // btop updates at slower 300ms rate
            if last_btop_update.elapsed() >= btop_interval {
                sim.update_btop_panel();
                last_btop_update = Instant::now();
            }
        }

        // Auto-cycle through panels (btop panel dwells 2x longer)
        let dwell = if current_panel == 3 {
            cycle_interval * 2
        } else {
            cycle_interval
        };
        if auto_cycle && !paused && last_cycle.elapsed() >= dwell {
            current_panel = (current_panel + 1) % 7;
            last_cycle = Instant::now();
        }

        let elapsed = start_time.elapsed().as_secs_f32();

        terminal.draw(|f| {
            let size = f.area();

            // Layout: header, main graph, footer
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(2), // Header
                    Constraint::Min(10),   // Graph
                    Constraint::Length(2), // Footer
                ])
                .split(size);

            // Render header
            render_header(f, chunks[0], current_panel, elapsed, paused, auto_cycle);

            // Render current panel
            panels::render_panel(
                current_panel,
                f,
                chunks[1],
                &mut sim,
                &gradients,
                debug_fill,
            );

            // Render footer
            render_footer(f, chunks[2], debug_fill);
        })?;

        // Handle input
        if event::poll(std::time::Duration::from_millis(150))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char(' ') => paused = !paused,
                    KeyCode::Char('d') | KeyCode::Char('D') => debug_fill = !debug_fill,
                    KeyCode::Char('a') | KeyCode::Char('A') => {
                        auto_cycle = !auto_cycle;
                        last_cycle = Instant::now();
                    }
                    KeyCode::Left => {
                        current_panel = if current_panel == 0 {
                            6
                        } else {
                            current_panel - 1
                        };
                        last_cycle = Instant::now();
                    }
                    KeyCode::Right => {
                        current_panel = (current_panel + 1) % 7;
                        last_cycle = Instant::now();
                    }
                    KeyCode::Up if current_panel == 3 => {
                        sim.btop_scroll = sim.btop_scroll.saturating_sub(1);
                    }
                    KeyCode::Down if current_panel == 3 => {
                        sim.btop_scroll = sim.btop_scroll.saturating_add(1);
                    }
                    _ => {}
                }
            }
        }
    }

    // Terminal cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

// <FILE>examples/demo/main.rs</FILE> - <DESC>Demo orchestrator</DESC>
// <VERS>END OF VERSION: 1.8.0</VERS>

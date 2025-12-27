// <FILE>examples/demo/panels/mod.rs</FILE> - <DESC>Panel renderer module exports</DESC>
// <VERS>VERSION: 1.3.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Moved btop to panel 3 (4th position)</CLOG>

//! Panel rendering functions for the bgraph demo carousel.

mod fnc_render_btop;
mod fnc_render_compare;
mod fnc_render_cpu_overlaid;
mod fnc_render_cpu_stacked;
mod fnc_render_net_horizontal;
mod fnc_render_net_mirrored;
mod fnc_render_net_vertical;

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::cls_simulation::Simulation;
use crate::gradients::Gradients;

/// Render the panel at the given index.
pub fn render_panel(
    panel: usize,
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    debug_fill: bool,
) {
    match panel {
        0 => fnc_render_cpu_overlaid::render(f, area, sim, gradients, debug_fill),
        1 => fnc_render_cpu_stacked::render(f, area, sim, gradients, debug_fill),
        2 => fnc_render_net_horizontal::render(f, area, sim, gradients, debug_fill),
        3 => fnc_render_btop::render(f, area, sim, gradients, debug_fill),
        4 => fnc_render_net_vertical::render(f, area, sim, gradients, debug_fill),
        5 => fnc_render_net_mirrored::render(f, area, sim, gradients, debug_fill),
        6 => fnc_render_compare::render(f, area, sim, gradients, debug_fill),
        _ => {}
    }
}

// <FILE>examples/demo/panels/mod.rs</FILE> - <DESC>Panel renderer module exports</DESC>
// <VERS>END OF VERSION: 1.3.0</VERS>

// <FILE>examples/demo/render/mod.rs</FILE> - <DESC>Render helper module exports</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial creation</CLOG>

//! Rendering helper functions for the bgraph demo.

mod fnc_render_debug_fill;
mod fnc_render_footer;
mod fnc_render_header;
mod fnc_render_y_scale;

pub use fnc_render_debug_fill::render_debug_fill;
pub use fnc_render_footer::render_footer;
pub use fnc_render_header::render_header;
pub use fnc_render_y_scale::{render_y_scale_aligned, render_y_scale_colored};

// <FILE>examples/demo/render/mod.rs</FILE> - <DESC>Render helper module exports</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

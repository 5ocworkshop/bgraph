// <FILE>src/functions/mod.rs</FILE> - <DESC>Functions module exports</DESC>
// <VERS>VERSION: 1.4.0</VERS>
// <WCTX>bgraph OFPF refactor: Shared helpers</WCTX>
// <CLOG>Added shared braille tables and normalization helpers</CLOG>

mod fnc_braille_tables;
mod fnc_color_interpolate;
mod fnc_get_braille_symbols;
mod fnc_normalize;
mod fnc_render_block;
mod fnc_render_braille;
mod fnc_sample;
mod fnc_snap_height;

pub(crate) use fnc_braille_tables::{BRAILLE_FILL_4X, BRAILLE_FILL_8X};
pub use fnc_color_interpolate::interpolate_color;
pub use fnc_get_braille_symbols::{get_braille_symbols, get_braille_symbols_inverted};
pub(crate) use fnc_normalize::{normalize_value, sanitize_value};
pub use fnc_render_block::render_block;
pub use fnc_render_braille::render_braille;
pub(crate) use fnc_sample::sample_f32;
pub use fnc_snap_height::{
    snap_graph_area, snap_graph_area_with_base, snap_height, snap_height_with_base,
};

// <FILE>src/functions/mod.rs</FILE> - <DESC>Functions module exports</DESC>
// <VERS>END OF VERSION: 1.4.0</VERS>

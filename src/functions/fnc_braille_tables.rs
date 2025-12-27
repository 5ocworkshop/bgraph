// <FILE>src/functions/fnc_braille_tables.rs</FILE> - <DESC>Shared braille fill tables</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph OFPF refactor: Shared braille tables</WCTX>
// <CLOG>Extracted 4x/8x braille fill tables for reuse</CLOG>

/// Braille patterns for vertical fill (0-4 rows filled from bottom).
/// Each braille cell has 4 rows; these patterns fill both columns.
pub(crate) const BRAILLE_FILL_4X: [char; 5] = [
    '\u{2800}', // 0 rows: ⠀ (empty)
    '\u{28C0}', // 1 row:  ⣀ (dots 7,8 - bottom)
    '\u{28E4}', // 2 rows: ⣤ (dots 3,6,7,8)
    '\u{28F6}', // 3 rows: ⣶ (dots 2,3,5,6,7,8)
    '\u{28FF}', // 4 rows: ⣿ (all dots - full)
];

/// High-resolution braille patterns (0-8 sub-levels per cell).
/// Right column fills first for half-steps, giving 8 levels in a single cell.
pub(crate) const BRAILLE_FILL_8X: [char; 9] = [
    '\u{2800}', // 0/8: ⠀ (empty)
    '\u{2880}', // 1/8: ⢀ (dot 8 - bottom right only)
    '\u{28C0}', // 2/8: ⣀ (dots 7,8 - bottom row both)
    '\u{28E0}', // 3/8: ⣠ (+ dot 6 - second row right)
    '\u{28E4}', // 4/8: ⣤ (+ dot 3 - second row both)
    '\u{28F4}', // 5/8: ⣴ (+ dot 5 - third row right)
    '\u{28F6}', // 6/8: ⣶ (+ dot 2 - third row both)
    '\u{28FE}', // 7/8: ⣾ (+ dot 4 - top row right)
    '\u{28FF}', // 8/8: ⣿ (all dots - full)
];

// <FILE>src/functions/fnc_braille_tables.rs</FILE> - <DESC>Shared braille fill tables</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

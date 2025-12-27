// <FILE>src/functions/fnc_get_braille_symbols.rs</FILE> - <DESC>btop-style Braille symbol lookup table</DESC>
// <VERS>VERSION: 1.2.0</VERS>
// <WCTX>bgraph: Inverted braille symbols for mirrored graphs</WCTX>
// <CLOG>Added BRAILLE_SYMBOLS_INVERTED for top-down fill rendering</CLOG>

/// btop-style Braille graph symbols: 5×5 lookup table
///
/// This is a const static array for zero-cost access at runtime.
/// Row index = previous value (0-4), Column index = current value (0-4).
/// Creates smooth filled area graph transitions.
///
/// # The Braille Encoding
///
/// Each Unicode Braille character represents a transition from the previous
/// data point's level to the current data point's level:
///
/// ```text
///                   Current Level →
///               0    1    2    3    4
///            ┌─────────────────────────┐
/// Prev   0   │ ' ' '⢀' '⢠' '⢰' '⢸' │  (Empty → ...)
/// Level  1   │ '⡀' '⣀' '⣠' '⣰' '⣸' │  (25% → ...)
///   ↓    2   │ '⡄' '⣄' '⣤' '⣴' '⣼' │  (50% → ...)
///        3   │ '⡆' '⣆' '⣦' '⣶' '⣾' │  (75% → ...)
///        4   │ '⡇' '⣇' '⣧' '⣷' '⣿' │  (Full → ...)
///            └─────────────────────────┘
/// ```
///
/// # Credit
///
/// This lookup table technique was pioneered by [btop](https://github.com/aristocratos/btop)
/// (Copyright © 2021 Jakob P. Liljenberg).
pub const BRAILLE_SYMBOLS: [[char; 5]; 5] = [
    [' ', '⢀', '⢠', '⢰', '⢸'],
    ['⡀', '⣀', '⣠', '⣰', '⣸'],
    ['⡄', '⣄', '⣤', '⣴', '⣼'],
    ['⡆', '⣆', '⣦', '⣶', '⣾'],
    ['⡇', '⣇', '⣧', '⣷', '⣿'],
];

/// btop-style Braille graph symbols (inverted): 5×5 lookup table
///
/// Same encoding as [`BRAILLE_SYMBOLS`] but fills from TOP dots down instead
/// of bottom dots up. Used for inverted/mirrored graphs where data should
/// appear to grow downward from a zero line.
///
/// ```text
///                   Current Level →
///               0    1    2    3    4
///            ┌─────────────────────────┐
/// Prev   0   │ ' ' '⠈' '⠘' '⠸' '⢸' │  (Empty → ...)
/// Level  1   │ '⠁' '⠉' '⠙' '⠹' '⢹' │  (25% → ...)
///   ↓    2   │ '⠃' '⠋' '⠛' '⠻' '⢻' │  (50% → ...)
///        3   │ '⠇' '⠏' '⠟' '⠿' '⢿' │  (75% → ...)
///        4   │ '⡇' '⡏' '⡟' '⡿' '⣿' │  (Full → ...)
///            └─────────────────────────┘
/// ```
pub const BRAILLE_SYMBOLS_INVERTED: [[char; 5]; 5] = [
    [' ', '⠈', '⠘', '⠸', '⢸'],
    ['⠁', '⠉', '⠙', '⠹', '⢹'],
    ['⠃', '⠋', '⠛', '⠻', '⢻'],
    ['⠇', '⠏', '⠟', '⠿', '⢿'],
    ['⡇', '⡏', '⡟', '⡿', '⣿'],
];

/// Returns a reference to the btop-style Braille symbol lookup table.
///
/// This is a convenience function that returns the [`BRAILLE_SYMBOLS`] constant.
/// For direct access, prefer using the constant directly.
#[inline]
pub fn get_braille_symbols() -> &'static [[char; 5]; 5] {
    &BRAILLE_SYMBOLS
}

/// Returns a reference to the inverted Braille symbol lookup table.
///
/// Use this for graphs where data should fill from TOP down instead of
/// bottom up. Useful for mirrored visualizations.
#[inline]
pub fn get_braille_symbols_inverted() -> &'static [[char; 5]; 5] {
    &BRAILLE_SYMBOLS_INVERTED
}

// <FILE>src/functions/fnc_get_braille_symbols.rs</FILE> - <DESC>btop-style Braille symbol lookup table</DESC>
// <VERS>END OF VERSION: 1.2.0</VERS>

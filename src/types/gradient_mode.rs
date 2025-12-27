// <FILE>src/types/gradient_mode.rs</FILE> - <DESC>Gradient coloring mode enum</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: btop-inspired gradient modes</WCTX>
// <CLOG>Initial creation with Value and Position modes</CLOG>

/// Controls how gradient colors are applied to graph elements.
///
/// # Example
///
/// ```
/// use bgraph::GradientMode;
///
/// // Value mode: color based on data value (default, more information-dense)
/// let mode = GradientMode::Value;
///
/// // Position mode: color based on vertical position (btop-style, more intuitive)
/// let mode = GradientMode::Position;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GradientMode {
    /// Color each element based on its data value (0-100%).
    ///
    /// This is the default mode. Each braille character gets a color
    /// based on the actual data value at that position. More information-dense
    /// as color changes reflect value changes anywhere in the graph.
    #[default]
    Value,

    /// Color each row based on its vertical position (btop-style).
    ///
    /// Top rows get "hot" colors (high gradient values), bottom rows get
    /// "cool" colors (low gradient values). Creates a strong visual
    /// reinforcement where "higher = hotter" physically matches the graph.
    /// Each entire row uses the same color.
    Position,
}

// <FILE>src/types/gradient_mode.rs</FILE> - <DESC>Gradient coloring mode enum</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

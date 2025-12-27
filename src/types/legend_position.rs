// <FILE>src/types/legend_position.rs</FILE> - <DESC>Legend position enum for multi-series graphs</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph roadmap: Multi-series support</WCTX>
// <CLOG>Initial implementation of LegendPosition enum</CLOG>

/// Position of the legend in multi-series graphs
///
/// Controls where the legend is rendered relative to the graph area.
///
/// # Example
/// ```rust
/// use bgraph::LegendPosition;
///
/// let position = LegendPosition::TopRight; // Default
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LegendPosition {
    /// Legend in top-right corner (default)
    #[default]
    TopRight,
    /// Legend in top-left corner
    TopLeft,
    /// Legend in bottom-right corner
    BottomRight,
    /// Legend in bottom-left corner
    BottomLeft,
}

// <FILE>src/types/legend_position.rs</FILE> - <DESC>Legend position enum for multi-series graphs</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

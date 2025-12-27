// <FILE>src/types/split_direction.rs</FILE> - <DESC>Split direction enum for dual graphs</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: Vertical split support for dual graphs</WCTX>
// <CLOG>Initial creation</CLOG>

/// Direction for splitting dual graph layouts
///
/// # Example
/// ```
/// use bgraph::{DualTimeSeries, SplitDirection};
///
/// let graph = DualTimeSeries::new()
///     .split_direction(SplitDirection::Vertical)
///     .split_ratio(0.5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitDirection {
    /// Split horizontally: left | right (default)
    #[default]
    Horizontal,
    /// Split vertically: top / bottom
    Vertical,
}

// <FILE>src/types/split_direction.rs</FILE> - <DESC>Split direction enum for dual graphs</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

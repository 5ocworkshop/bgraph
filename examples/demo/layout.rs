// <FILE>examples/demo/layout.rs</FILE> - <DESC>Layout utility helpers</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph demo refactoring</WCTX>
// <CLOG>Initial extraction from demo_v2.rs</CLOG>

//! Layout utility functions for the bgraph demo.

use ratatui::layout::Rect;

/// Extract the inner area of a block (1 cell padding on all sides).
#[inline]
pub fn inner_area(area: Rect) -> Rect {
    Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    )
}

/// Add left margin for Y-axis scale labels.
#[inline]
pub fn with_scale_margin(area: Rect) -> Rect {
    Rect::new(
        area.x + 5,
        area.y,
        area.width.saturating_sub(5),
        area.height,
    )
}

/// Shrink area from the bottom by N lines.
#[inline]
pub fn shrink_bottom(area: Rect, lines: u16) -> Rect {
    Rect::new(
        area.x,
        area.y,
        area.width,
        area.height.saturating_sub(lines),
    )
}

// <FILE>examples/demo/layout.rs</FILE> - <DESC>Layout utility helpers</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

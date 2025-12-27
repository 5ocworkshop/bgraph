// <FILE>src/functions/fnc_snap_height.rs</FILE> - <DESC>Snap graph height for clean braille divisions</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: Height snapping for intuitive scale divisions</WCTX>
// <CLOG>Initial creation with snap_height and snap_graph_area</CLOG>

//! Height snapping utilities for clean braille scale divisions.
//!
//! Braille rendering provides 5 vertical sub-levels per terminal row.
//! For scale markers (like 50%) to align with visual boundaries,
//! the graph height should divide the data range cleanly.

use ratatui::layout::Rect;

/// Snap height for clean braille divisions.
///
/// Snaps to heights that produce intuitive scale divisions AND
/// ensure 50% lands on a clean row boundary. Target heights are
/// even divisors of 100: 4, 10, 20, 50.
///
/// # Arguments
/// * `available` - The available height in terminal rows
///
/// # Returns
/// A height ≤ `available` that produces clean visual divisions.
///
/// # Example
/// ```
/// use bgraph::snap_height;
///
/// assert_eq!(snap_height(12), 10);  // Snap to multiple of 10
/// assert_eq!(snap_height(8), 8);    // 8 = multiple of 4
/// assert_eq!(snap_height(7), 4);    // Snap down to 4
/// assert_eq!(snap_height(3), 2);    // Snap to even
/// assert_eq!(snap_height(23), 20);  // Snap to multiple of 10
/// ```
pub fn snap_height(available: u16) -> u16 {
    // Target heights: even divisors of 100 for clean percentages AND 50% alignment
    // 50 → 2% per row, 20 → 5% per row, 10 → 10% per row, 4 → 25% per row
    const NICE_HEIGHTS: [u16; 4] = [50, 20, 10, 4];

    for &h in &NICE_HEIGHTS {
        if available >= h {
            return (available / h) * h;
        }
    }

    // Minimum: even number for 50% alignment
    if available >= 2 {
        return available - (available % 2);
    }

    available
}

/// Snap with a custom base divisor for non-percentage ranges.
///
/// Use this when your data range isn't 0-100% and you want
/// divisions that align with your specific scale.
///
/// # Arguments
/// * `available` - The available height in terminal rows
/// * `base` - Preferred divisor (e.g., 8 for 0-1000 range with 125 per row)
///
/// # Example
/// ```
/// use bgraph::snap_height_with_base;
///
/// // For a 0-1000 range, snap to multiples of 8 for 125 per row
/// assert_eq!(snap_height_with_base(15, 8), 8);
/// assert_eq!(snap_height_with_base(20, 8), 16);
/// ```
pub fn snap_height_with_base(available: u16, base: u16) -> u16 {
    if base == 0 || available < base {
        return snap_height(available);
    }

    let snapped = (available / base) * base;
    if snapped >= 2 {
        snapped
    } else {
        snap_height(available)
    }
}

/// Adjusts a Rect to have a snapped height, centering vertically.
///
/// This is a convenience function that applies [`snap_height`] to a
/// layout Rect and centers the result in the original area.
///
/// # Arguments
/// * `area` - The original layout area
///
/// # Returns
/// A new Rect with snapped height, vertically centered.
///
/// # Example
/// ```
/// use bgraph::snap_graph_area;
/// use ratatui::layout::Rect;
///
/// let area = Rect::new(0, 0, 80, 12);
/// let snapped = snap_graph_area(area);
/// assert_eq!(snapped.height, 10);  // Snapped to multiple of 10
/// assert_eq!(snapped.y, 1);        // Centered (1 row offset)
/// ```
pub fn snap_graph_area(area: Rect) -> Rect {
    let snapped_height = snap_height(area.height);
    let y_offset = (area.height - snapped_height) / 2;
    Rect::new(area.x, area.y + y_offset, area.width, snapped_height)
}

/// Adjusts a Rect with custom base divisor, centering vertically.
///
/// # Arguments
/// * `area` - The original layout area
/// * `base` - Preferred height divisor
///
/// # Returns
/// A new Rect with snapped height, vertically centered.
pub fn snap_graph_area_with_base(area: Rect, base: u16) -> Rect {
    let snapped_height = snap_height_with_base(area.height, base);
    let y_offset = (area.height - snapped_height) / 2;
    Rect::new(area.x, area.y + y_offset, area.width, snapped_height)
}

// <FILE>src/functions/fnc_snap_height.rs</FILE> - <DESC>Snap graph height for clean braille divisions</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

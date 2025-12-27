// <FILE>tests/functions/test_fnc_snap_height.rs</FILE> - <DESC>Tests for height snapping utilities</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: Height snapping for intuitive scale divisions</WCTX>
// <CLOG>Initial creation with comprehensive snap_height tests</CLOG>

use bgraph::{snap_graph_area, snap_graph_area_with_base, snap_height, snap_height_with_base};
use ratatui::layout::Rect;

// ============================================================================
// snap_height tests
// ============================================================================

#[test]
fn snap_height_prefers_nice_heights() {
    // NICE_HEIGHTS = [50, 20, 10, 4]
    // Returns largest multiple of smallest nice height that fits
    assert_eq!(snap_height(10), 10);
    assert_eq!(snap_height(12), 10);
    assert_eq!(snap_height(15), 10);
    assert_eq!(snap_height(19), 10);
    assert_eq!(snap_height(20), 20);
    assert_eq!(snap_height(23), 20);
    assert_eq!(snap_height(30), 20); // (30/20)*20 = 20
    assert_eq!(snap_height(40), 40); // (40/20)*20 = 40
}

#[test]
fn snap_height_falls_back_to_multiples_of_4() {
    // Heights 4-9 snap to 4 (25% per row) for 50% alignment
    assert_eq!(snap_height(4), 4);
    assert_eq!(snap_height(5), 4);
    assert_eq!(snap_height(6), 4);
    assert_eq!(snap_height(7), 4);
    assert_eq!(snap_height(8), 8); // 8 snaps to 4*2=8
    assert_eq!(snap_height(9), 8); // 9 snaps to 4*2=8
}

#[test]
fn snap_height_minimum_is_even() {
    assert_eq!(snap_height(4), 4);
    assert_eq!(snap_height(3), 2);
    assert_eq!(snap_height(2), 2);
}

#[test]
fn snap_height_tiny_values() {
    assert_eq!(snap_height(1), 1);
    assert_eq!(snap_height(0), 0);
}

#[test]
fn snap_height_large_values() {
    assert_eq!(snap_height(100), 100); // (100/50)*50 = 100
    assert_eq!(snap_height(99), 50); // (99/50)*50 = 50
    assert_eq!(snap_height(55), 50); // (55/50)*50 = 50
    assert_eq!(snap_height(75), 50); // (75/50)*50 = 50
    assert_eq!(snap_height(150), 150); // (150/50)*50 = 150
}

// ============================================================================
// snap_height_with_base tests
// ============================================================================

#[test]
fn snap_height_with_base_uses_custom_divisor() {
    // Base 8: for ranges like 0-1000 (125 per row)
    assert_eq!(snap_height_with_base(15, 8), 8);
    assert_eq!(snap_height_with_base(16, 8), 16);
    assert_eq!(snap_height_with_base(20, 8), 16);
    assert_eq!(snap_height_with_base(24, 8), 24);
}

#[test]
fn snap_height_with_base_falls_back_when_too_small() {
    // When available < base, fall back to standard snap_height
    assert_eq!(snap_height_with_base(5, 8), 4); // Falls back to snap_height(5) = 4
    assert_eq!(snap_height_with_base(3, 8), 2); // Falls back to snap_height(3) = 2
}

#[test]
fn snap_height_with_base_zero_uses_default() {
    assert_eq!(snap_height_with_base(12, 0), 10); // Falls back to snap_height
}

// ============================================================================
// snap_graph_area tests
// ============================================================================

#[test]
fn snap_graph_area_centers_vertically() {
    let area = Rect::new(0, 0, 80, 12);
    let snapped = snap_graph_area(area);

    assert_eq!(snapped.height, 10); // Snapped to 10
    assert_eq!(snapped.y, 1); // Centered: (12-10)/2 = 1
    assert_eq!(snapped.x, 0); // X unchanged
    assert_eq!(snapped.width, 80); // Width unchanged
}

#[test]
fn snap_graph_area_no_change_when_already_aligned() {
    let area = Rect::new(5, 10, 60, 20);
    let snapped = snap_graph_area(area);

    assert_eq!(snapped.height, 20);
    assert_eq!(snapped.y, 10); // No offset needed
}

#[test]
fn snap_graph_area_preserves_position() {
    let area = Rect::new(10, 5, 40, 17);
    let snapped = snap_graph_area(area);

    assert_eq!(snapped.height, 10); // 17 -> 10
    assert_eq!(snapped.y, 5 + 3); // (17-10)/2 = 3 offset
    assert_eq!(snapped.x, 10); // X preserved
    assert_eq!(snapped.width, 40); // Width preserved
}

// ============================================================================
// snap_graph_area_with_base tests
// ============================================================================

#[test]
fn snap_graph_area_with_base_uses_custom_divisor() {
    let area = Rect::new(0, 0, 80, 18);
    let snapped = snap_graph_area_with_base(area, 8);

    assert_eq!(snapped.height, 16); // 18 -> 16 (nearest multiple of 8)
    assert_eq!(snapped.y, 1); // (18-16)/2 = 1
}

// ============================================================================
// Division alignment verification
// ============================================================================

#[test]
fn verify_10_row_divisions() {
    // 10 rows with 5 braille levels each = 50 total levels
    // For 0-100% range: each level = 2%
    let height = snap_height(10);
    assert_eq!(height, 10);

    let levels_per_row = 5;
    let total_levels = height as u32 * levels_per_row;
    assert_eq!(total_levels, 50);

    // 100% / 50 levels = 2% per level
    let percent_per_level = 100.0 / total_levels as f32;
    assert!((percent_per_level - 2.0).abs() < 0.001);
}

#[test]
fn verify_4_row_divisions() {
    // 4 rows with 5 braille levels each = 20 total levels
    // For 0-100% range: each level = 5%
    let height = snap_height(5); // 5 snaps to 4
    assert_eq!(height, 4);

    let levels_per_row = 5;
    let total_levels = height as u32 * levels_per_row;
    assert_eq!(total_levels, 20);

    // 100% / 20 levels = 5% per level
    let percent_per_level = 100.0 / total_levels as f32;
    assert!((percent_per_level - 5.0).abs() < 0.001);
}

#[test]
fn verify_50_percent_alignment() {
    // For any even height, 50% should land on a row boundary
    for available in [4, 6, 8, 10, 12, 20] {
        let height = snap_height(available);
        // 50% is at row (height / 2), which is always a whole number for even heights
        assert_eq!(height % 2, 0, "Height {} should be even", height);
    }
}

// <FILE>tests/functions/test_fnc_snap_height.rs</FILE> - <DESC>Tests for height snapping utilities</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

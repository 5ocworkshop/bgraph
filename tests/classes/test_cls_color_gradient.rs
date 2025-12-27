// <FILE>tests/classes/test_cls_color_gradient.rs</FILE> - <DESC>Tests for ColorGradient</DESC>
// <VERS>VERSION: 2.2.0</VERS>
// <WCTX>bgraph roadmap: Smooth RGB interpolation</WCTX>
// <CLOG>Verify NaN stop handling and precompute output</CLOG>

use bgraph::ColorGradient;
use ratatui::style::Color;

/// Helper to check if a color matches expected RGB values
fn assert_color_rgb(color: Color, expected_r: u8, expected_g: u8, expected_b: u8) {
    match color {
        Color::Rgb(r, g, b) => {
            assert_eq!(
                (r, g, b),
                (expected_r, expected_g, expected_b),
                "Expected RGB({}, {}, {}), got RGB({}, {}, {})",
                expected_r,
                expected_g,
                expected_b,
                r,
                g,
                b
            );
        }
        other => panic!("Expected Color::Rgb, got {:?}", other),
    }
}

#[test]
fn test_empty_gradient_returns_white() {
    let gradient = ColorGradient::new();
    assert_eq!(gradient.get_color(0.5), Color::White);
}

#[test]
fn test_single_stop_returns_that_color() {
    let gradient = ColorGradient::new().add_stop(0.5, Color::Red);
    // Single stop always returns that color (no interpolation needed)
    assert_eq!(gradient.get_color(0.0), Color::Red);
    assert_eq!(gradient.get_color(0.5), Color::Red);
    assert_eq!(gradient.get_color(1.0), Color::Red);
}

#[test]
fn test_two_stops_interpolation() {
    let gradient = ColorGradient::new()
        .add_stop(0.0, Color::Green) // RGB(0, 255, 0)
        .add_stop(1.0, Color::Red); // RGB(255, 0, 0)

    // At 0.0, should be Green (RGB)
    assert_color_rgb(gradient.get_color(0.0), 0, 255, 0);

    // At 1.0, should be Red (RGB)
    assert_color_rgb(gradient.get_color(1.0), 255, 0, 0);

    // At 0.5, should be Yellow-ish (midpoint: 127, 127, 0)
    assert_color_rgb(gradient.get_color(0.5), 127, 127, 0);

    // At 0.25, closer to Green (63, 191, 0)
    assert_color_rgb(gradient.get_color(0.25), 63, 191, 0);
}

#[test]
fn test_three_stops() {
    let gradient = ColorGradient::new()
        .add_stop(0.0, Color::Green) // RGB(0, 255, 0)
        .add_stop(0.5, Color::Yellow) // RGB(255, 255, 0)
        .add_stop(1.0, Color::Red); // RGB(255, 0, 0)

    // At exact stops
    assert_color_rgb(gradient.get_color(0.0), 0, 255, 0);
    assert_color_rgb(gradient.get_color(0.5), 255, 255, 0);
    assert_color_rgb(gradient.get_color(1.0), 255, 0, 0);

    // Between green and yellow at 0.25 (midpoint: 127, 255, 0)
    assert_color_rgb(gradient.get_color(0.25), 127, 255, 0);

    // Between yellow and red at 0.75 (midpoint: 255, 127, 0)
    assert_color_rgb(gradient.get_color(0.75), 255, 127, 0);
}

#[test]
fn test_value_clamping() {
    let gradient = ColorGradient::new()
        .add_stop(0.0, Color::Blue) // RGB(0, 0, 255)
        .add_stop(1.0, Color::Red); // RGB(255, 0, 0)

    // Values below 0 should clamp to first stop
    assert_color_rgb(gradient.get_color(-1.0), 0, 0, 255);

    // Values above 1 should clamp to last stop
    assert_color_rgb(gradient.get_color(2.0), 255, 0, 0);
}

#[test]
fn test_position_clamping() {
    let gradient = ColorGradient::new()
        .add_stop(-0.5, Color::Blue) // Should clamp to 0.0
        .add_stop(1.5, Color::Red); // Should clamp to 1.0

    // At 0.0, should be Blue (clamped from -0.5)
    assert_color_rgb(gradient.get_color(0.0), 0, 0, 255);

    // At 1.0, should be Red (clamped from 1.5)
    assert_color_rgb(gradient.get_color(1.0), 255, 0, 0);
}

#[test]
fn test_nan_position_handling() {
    // NaN should be handled gracefully (clamped to 0.0)
    let gradient = ColorGradient::new()
        .add_stop(f32::NAN, Color::Blue)
        .add_stop(1.0, Color::Red);

    // NaN stop should be treated as position 0.0
    assert_color_rgb(gradient.get_color(0.0), 0, 0, 255);
}

#[test]
fn test_nan_value_handling() {
    let gradient = ColorGradient::new()
        .add_stop(0.0, Color::Blue)
        .add_stop(1.0, Color::Red);

    // NaN value is clamped; clamp(NaN, 0.0, 1.0) returns max (1.0)
    let color = gradient.get_color(f32::NAN);
    // Clamped to 1.0, which is beyond the last stop, so returns the last stop directly
    assert_eq!(color, Color::Red);
}

#[test]
fn test_stops_are_sorted() {
    // Add stops out of order
    let gradient = ColorGradient::new()
        .add_stop(1.0, Color::Red) // RGB(255, 0, 0)
        .add_stop(0.0, Color::Blue) // RGB(0, 0, 255)
        .add_stop(0.5, Color::Green); // RGB(0, 255, 0)

    // Should work correctly due to internal sorting
    assert_color_rgb(gradient.get_color(0.0), 0, 0, 255);
    assert_color_rgb(gradient.get_color(0.5), 0, 255, 0);
    assert_color_rgb(gradient.get_color(1.0), 255, 0, 0);
}

#[test]
fn test_default_is_empty() {
    let gradient = ColorGradient::default();
    assert_eq!(gradient.get_color(0.5), Color::White);
}

#[test]
fn test_smooth_interpolation_midpoint() {
    // Test that interpolation produces correct midpoint values
    let gradient = ColorGradient::new()
        .add_stop(0.0, Color::Rgb(0, 0, 0)) // Black
        .add_stop(1.0, Color::Rgb(100, 200, 50)); // Custom color

    // At midpoint, should be exactly half
    assert_color_rgb(gradient.get_color(0.5), 50, 100, 25);
}

#[test]
fn test_precompute_matches_get_color() {
    let gradient = ColorGradient::two_point(Color::Rgb(0, 0, 0), Color::Rgb(100, 100, 100));
    let table = gradient.precompute();

    assert_color_rgb(table[0], 0, 0, 0);
    assert_color_rgb(table[50], 50, 50, 50);
    assert_color_rgb(table[100], 100, 100, 100);
}

// <FILE>tests/classes/test_cls_color_gradient.rs</FILE> - <DESC>Tests for ColorGradient</DESC>
// <VERS>END OF VERSION: 2.2.0</VERS>

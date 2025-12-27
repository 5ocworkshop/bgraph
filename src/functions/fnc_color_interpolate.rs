// <FILE>src/functions/fnc_color_interpolate.rs</FILE> - <DESC>RGB color interpolation for smooth gradients</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph roadmap: Smooth RGB interpolation</WCTX>
// <CLOG>Initial implementation of linear RGB interpolation</CLOG>

use ratatui::style::Color;

/// Interpolate between two colors using linear RGB blending
///
/// # Arguments
/// * `c1` - Starting color
/// * `c2` - Ending color
/// * `p1` - Position of c1 (0.0-1.0)
/// * `p2` - Position of c2 (0.0-1.0)
/// * `value` - Target position to interpolate at
///
/// # Returns
/// Interpolated color as Color::Rgb
pub fn interpolate_color(c1: Color, c2: Color, p1: f32, p2: f32, value: f32) -> Color {
    // Calculate interpolation factor (0.0 = c1, 1.0 = c2)
    let range = p2 - p1;
    let t = if range.abs() < 0.0001 {
        0.5 // Zero range - return midpoint
    } else {
        ((value - p1) / range).clamp(0.0, 1.0)
    };

    // Extract RGB components
    let (r1, g1, b1) = color_to_rgb(c1);
    let (r2, g2, b2) = color_to_rgb(c2);

    // Linear interpolation
    let r = (r1 as f32 + (r2 as f32 - r1 as f32) * t) as u8;
    let g = (g1 as f32 + (g2 as f32 - g1 as f32) * t) as u8;
    let b = (b1 as f32 + (b2 as f32 - b1 as f32) * t) as u8;

    Color::Rgb(r, g, b)
}

/// Convert ratatui Color to RGB tuple
fn color_to_rgb(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Black => (0, 0, 0),
        Color::Red => (255, 0, 0),
        Color::Green => (0, 255, 0),
        Color::Yellow => (255, 255, 0),
        Color::Blue => (0, 0, 255),
        Color::Magenta => (255, 0, 255),
        Color::Cyan => (0, 255, 255),
        Color::Gray => (128, 128, 128),
        Color::DarkGray => (64, 64, 64),
        Color::LightRed => (255, 128, 128),
        Color::LightGreen => (128, 255, 128),
        Color::LightYellow => (255, 255, 128),
        Color::LightBlue => (128, 128, 255),
        Color::LightMagenta => (255, 128, 255),
        Color::LightCyan => (128, 255, 255),
        Color::White => (255, 255, 255),
        Color::Indexed(idx) => indexed_to_rgb(idx),
        Color::Reset => (255, 255, 255), // Default to white
    }
}

/// Convert 256-color index to RGB (approximate)
fn indexed_to_rgb(idx: u8) -> (u8, u8, u8) {
    match idx {
        0..=15 => {
            // Standard colors - approximate
            const COLORS: [(u8, u8, u8); 16] = [
                (0, 0, 0),
                (128, 0, 0),
                (0, 128, 0),
                (128, 128, 0),
                (0, 0, 128),
                (128, 0, 128),
                (0, 128, 128),
                (192, 192, 192),
                (128, 128, 128),
                (255, 0, 0),
                (0, 255, 0),
                (255, 255, 0),
                (0, 0, 255),
                (255, 0, 255),
                (0, 255, 255),
                (255, 255, 255),
            ];
            COLORS[idx as usize]
        }
        16..=231 => {
            // 6x6x6 color cube
            let idx = idx - 16;
            let r = (idx / 36) % 6;
            let g = (idx / 6) % 6;
            let b = idx % 6;
            (
                if r > 0 { r * 40 + 55 } else { 0 },
                if g > 0 { g * 40 + 55 } else { 0 },
                if b > 0 { b * 40 + 55 } else { 0 },
            )
        }
        232..=255 => {
            // Grayscale ramp
            let gray = (idx - 232) * 10 + 8;
            (gray, gray, gray)
        }
    }
}

// <FILE>src/functions/fnc_color_interpolate.rs</FILE> - <DESC>RGB color interpolation for smooth gradients</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

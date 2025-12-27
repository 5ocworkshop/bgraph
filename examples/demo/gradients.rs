// <FILE>examples/demo/gradients.rs</FILE> - <DESC>Gradient color definitions for demo</DESC>
// <VERS>VERSION: 1.1.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added btop panel gradients: CPU, memory categories, disk</CLOG>

//! Gradient color definitions for the bgraph demo.
//!
//! Provides pre-configured gradients for CPU cores, network, memory,
//! and btop-style position-based coloring.

use bgraph::ColorGradient;
use ratatui::style::Color;

/// All gradients used in the demo, pre-built for reuse.
#[allow(dead_code)]
pub struct Gradients {
    pub core: [ColorGradient; 4],
    pub rx: ColorGradient,
    pub tx: ColorGradient,
    pub memory: ColorGradient,
    pub btop: ColorGradient,
    pub btop_inverted: ColorGradient,
    // btop panel gradients
    pub btop_cpu: ColorGradient,
    pub btop_mem_used: ColorGradient,
    pub btop_mem_available: ColorGradient,
    pub btop_mem_cached: ColorGradient,
    pub btop_mem_free: ColorGradient,
    pub btop_disk_used: ColorGradient,
    pub btop_disk_free: ColorGradient,
}

impl Gradients {
    /// Create all demo gradients.
    pub fn new() -> Self {
        Self {
            core: [
                // Core 0: Red family
                ColorGradient::new()
                    .add_stop(0.0, Color::Rgb(180, 60, 60))
                    .add_stop(0.5, Color::Rgb(230, 90, 90))
                    .add_stop(1.0, Color::Rgb(255, 120, 120)),
                // Core 1: Green family
                ColorGradient::new()
                    .add_stop(0.0, Color::Rgb(60, 180, 60))
                    .add_stop(0.5, Color::Rgb(100, 220, 100))
                    .add_stop(1.0, Color::Rgb(140, 255, 140)),
                // Core 2: Cyan family
                ColorGradient::new()
                    .add_stop(0.0, Color::Rgb(60, 180, 200))
                    .add_stop(0.5, Color::Rgb(100, 220, 235))
                    .add_stop(1.0, Color::Rgb(150, 255, 255)),
                // Core 3: Yellow family
                ColorGradient::new()
                    .add_stop(0.0, Color::Rgb(200, 180, 60))
                    .add_stop(0.5, Color::Rgb(235, 220, 100))
                    .add_stop(1.0, Color::Rgb(255, 255, 150)),
            ],
            // Network RX: purple/violet family (btop-style download)
            rx: ColorGradient::new()
                .add_stop(0.0, Color::Rgb(100, 80, 180))
                .add_stop(0.5, Color::Rgb(150, 120, 220))
                .add_stop(1.0, Color::Rgb(200, 160, 255)),
            // Network TX: magenta/pink family (btop-style upload)
            tx: ColorGradient::new()
                .add_stop(0.0, Color::Rgb(140, 60, 140))
                .add_stop(0.5, Color::Rgb(200, 100, 180))
                .add_stop(1.0, Color::Rgb(255, 150, 220)),
            // Memory: blue → green → yellow → red
            memory: ColorGradient::new()
                .add_stop(0.0, Color::Rgb(100, 140, 230))
                .add_stop(0.4, Color::Rgb(100, 210, 100))
                .add_stop(0.7, Color::Rgb(250, 220, 80))
                .add_stop(1.0, Color::Rgb(255, 100, 100)),
            // btop-style position gradient: cool (bottom) → hot (top)
            btop: ColorGradient::three_point(
                Color::Rgb(80, 140, 200), // Cool blue (0%)
                Color::Rgb(255, 180, 80), // Warm orange (50%)
                Color::Rgb(255, 80, 80),  // Hot red (100%)
            ),
            // Inverted btop gradient for inverted graphs (peaks at bottom)
            btop_inverted: ColorGradient::three_point(
                Color::Rgb(255, 80, 80),  // Hot red (0%)
                Color::Rgb(255, 180, 80), // Warm orange (50%)
                Color::Rgb(80, 140, 200), // Cool blue (100%)
            ),
            // btop panel: CPU sparklines (green → yellow → red)
            btop_cpu: ColorGradient::three_point(
                Color::Rgb(119, 202, 155),
                Color::Rgb(203, 192, 108),
                Color::Rgb(220, 76, 76),
            ),
            // btop panel: memory used (dark red → bright red/pink)
            btop_mem_used: ColorGradient::three_point(
                Color::Rgb(0x59, 0x2b, 0x26),
                Color::Rgb(0xd9, 0x62, 0x6d),
                Color::Rgb(0xff, 0x47, 0x69),
            ),
            // btop panel: memory available (dark orange → bright orange)
            btop_mem_available: ColorGradient::three_point(
                Color::Rgb(0x4e, 0x3f, 0x0e),
                Color::Rgb(0xff, 0xd7, 0x7a),
                Color::Rgb(0xff, 0xb8, 0x14),
            ),
            // btop panel: memory cached (blue tones)
            btop_mem_cached: ColorGradient::three_point(
                Color::Rgb(0x16, 0x33, 0x50),
                Color::Rgb(0x74, 0xe6, 0xfc),
                Color::Rgb(0x26, 0xc5, 0xff),
            ),
            // btop panel: memory free (green tones)
            btop_mem_free: ColorGradient::three_point(
                Color::Rgb(0x38, 0x4f, 0x21),
                Color::Rgb(0xb5, 0xe6, 0x85),
                Color::Rgb(0xdc, 0xff, 0x85),
            ),
            // btop panel: disk used (yellow/gold)
            btop_disk_used: ColorGradient::three_point(
                Color::Rgb(102, 85, 0),
                Color::Rgb(204, 170, 0),
                Color::Rgb(255, 215, 0),
            ),
            // btop panel: disk free (cyan)
            btop_disk_free: ColorGradient::three_point(
                Color::Rgb(0, 68, 85),
                Color::Rgb(0, 139, 170),
                Color::Rgb(0, 215, 255),
            ),
        }
    }
}

impl Default for Gradients {
    fn default() -> Self {
        Self::new()
    }
}

/// Core display colors (non-gradient, for labels).
pub const CORE_COLORS: [Color; 4] = [
    Color::Rgb(255, 80, 80),  // Red
    Color::Rgb(80, 255, 80),  // Green
    Color::Rgb(80, 255, 255), // Cyan
    Color::Rgb(255, 255, 80), // Yellow
];

/// Network display colors.
pub const RX_COLOR: Color = Color::Rgb(150, 120, 220);
pub const TX_COLOR: Color = Color::Rgb(200, 100, 180);

/// btop panel main foreground color.
pub const BTOP_MAIN_FG: Color = Color::Rgb(204, 204, 204);

// <FILE>examples/demo/gradients.rs</FILE> - <DESC>Gradient color definitions for demo</DESC>
// <VERS>END OF VERSION: 1.1.0</VERS>

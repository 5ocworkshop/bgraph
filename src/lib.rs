// <FILE>src/lib.rs</FILE> - <DESC>bgraph: Braille-based terminal graphing library</DESC>
// <VERS>VERSION: 3.9.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Added BrailleVerticalGauge widget with 4x resolution</CLOG>

#![deny(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::all)]

//! # bgraph
//!
//! **btop-style Braille graphing for terminal UIs**
//!
//! High-resolution, smooth charts using Unicode Braille characters.
//! This library implements the innovative Braille graphing technique pioneered by
//! **[btop](https://github.com/aristocratos/btop)** (Copyright © 2021 Jakob P. Liljenberg).
//!
//! ## Features
//!
//! - **High Resolution**: 5 vertical levels per terminal cell using Braille characters
//! - **Scrolling Time Series**: O(1) ring buffer for real-time data ([`TimeSeries`])
//! - **Multi-Series Overlays**: Up to N series with legend support ([`MultiTimeSeries`])
//! - **Dual Graphs**: Side-by-side comparison views ([`DualTimeSeries`])
//! - **Smooth Gradients**: RGB interpolation for heat-map coloring ([`ColorGradient`])
//! - **Ratatui Integration**: Drop-in Widget and StatefulWidget implementations
//!
//! ## Quick Start
//!
//! ```rust
//! use bgraph::{Graph, DataSource};
//! use ratatui::style::{Color, Style};
//!
//! struct SineWave;
//! impl DataSource for SineWave {
//!     fn sample(&self, x: f32) -> f32 {
//!         (x * 2.0 * std::f32::consts::PI).sin()
//!     }
//! }
//!
//! let graph = Graph::new(&SineWave)
//!     .style(Style::default().fg(Color::Cyan))
//!     .x_range(0.0, 2.0)
//!     .y_range(-1.5, 1.5);
//! // frame.render_widget(graph, area);
//! ```
//!
//! ## Scrolling Time Series
//!
//! For real-time data, use [`TimeSeries`] with [`TimeSeriesState`]:
//!
//! ```rust
//! use bgraph::{TimeSeries, TimeSeriesState};
//!
//! // Create state with 100-point buffer, Y range 0-100
//! let mut state = TimeSeriesState::with_range(100, 0.0, 100.0);
//!
//! // Push new values (O(1) - oldest auto-removed)
//! state.push(42.0);
//!
//! // Render
//! let graph = TimeSeries::new();
//! // frame.render_stateful_widget(graph, area, &mut state);
//! ```
//!
//! ## Multi-Series with Legend
//!
//! Overlay multiple data series with automatic style cycling:
//!
//! ```rust
//! use bgraph::{MultiTimeSeries, MultiTimeSeriesState, LegendPosition};
//!
//! let mut state = MultiTimeSeriesState::with_range(4, 100, 0.0, 100.0);
//! state.set_label(0, "Core 0".to_string());
//! state.set_label(1, "Core 1".to_string());
//!
//! state.push(0, 45.0);  // Update series 0
//! state.push(1, 62.0);  // Update series 1
//!
//! let graph = MultiTimeSeries::new()
//!     .show_legend(true)
//!     .legend_position(LegendPosition::TopRight);
//! // frame.render_stateful_widget(graph, area, &mut state);
//! ```
//!
//! ## Heat-Map Gradients
//!
//! Add value-based coloring with smooth RGB interpolation:
//!
//! ```rust
//! use bgraph::{ColorGradient, TimeSeries};
//! use ratatui::style::Color;
//!
//! let gradient = ColorGradient::new()
//!     .add_stop(0.0, Color::Rgb(0, 150, 0))    // Green (low)
//!     .add_stop(0.5, Color::Rgb(255, 255, 0))  // Yellow (mid)
//!     .add_stop(1.0, Color::Rgb(255, 0, 0));   // Red (high)
//!
//! let graph = TimeSeries::new().gradient(gradient);
//! ```
//!
//! ## Widget Types
//!
//! | Widget | Pattern | Use Case |
//! |--------|---------|----------|
//! | [`Graph`] | `Widget` | Static data visualization |
//! | [`TimeSeries`] | `StatefulWidget` | Single scrolling series |
//! | [`DualTimeSeries`] | `StatefulWidget` | Side-by-side comparison |
//! | [`MultiTimeSeries`] | `StatefulWidget` | Multiple overlaid series |
//!
//! ## Rendering Modes
//!
//! - **`RenderMode::Braille`** (default): High-resolution 5-level filled area graphs
//! - **`RenderMode::Block`**: Legacy block characters for non-Unicode terminals

mod classes;
mod functions;
mod traits;
mod types;

pub use classes::{
    BrailleVerticalGauge, ColorGradient, DualGraph, DualTimeSeries, DualTimeSeriesState,
    FnDataSource, Graph, Meter, MiniGraph, MiniTimeSeries, MiniTimeSeriesState, MultiGraph,
    MultiTimeSeries, MultiTimeSeriesState, Series, TimeSeries, TimeSeriesState, VerticalGauge,
};
pub use functions::{
    snap_graph_area, snap_graph_area_with_base, snap_height, snap_height_with_base,
};
pub use traits::DataSource;
pub use types::{GradientMode, LegendPosition, RenderMode, SplitDirection};

// <FILE>src/lib.rs</FILE> - <DESC>bgraph: Braille-based terminal graphing library</DESC>
// <VERS>END OF VERSION: 3.9.0</VERS>

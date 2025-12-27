# bgraph v0.1.0 Release Notes (current)

> Note: This file name is historical. The content reflects the current v0.1.0 feature set.

## Overview

This release introduces major new features for time-series visualization, including scrolling graphs, dual-panel layouts, and multi-series overlays with legend support. These features bring bgraph closer to the full btop experience.

---

## New Features

### 1. Scrolling Time Series (`TimeSeries` + `TimeSeriesState`)

Create real-time scrolling graphs with O(1) push/pop performance using a ring buffer.

```rust
use bgraph::{TimeSeries, TimeSeriesState};

// Create state with 100-point buffer and fixed Y-range
let mut state = TimeSeriesState::with_range(100, 0.0, 100.0);

// In your update loop, push new values
state.push(cpu_usage);

// Render with StatefulWidget pattern
let graph = TimeSeries::new()
    .style(Style::default().fg(Color::Cyan));
frame.render_stateful_widget(graph, area, &mut state);
```

**Key APIs:**
- `TimeSeriesState::new(capacity)` - Auto-scaling Y-range
- `TimeSeriesState::with_range(capacity, y_min, y_max)` - Fixed Y-range
- `state.push(value)` - O(1) append, oldest value auto-removed when full
- `state.clear()` - Reset buffer

### 2. Dual Graph Layout (`DualGraph`, `DualTimeSeries`)

Render two graphs side-by-side with configurable split ratio.

```rust
use bgraph::{DualGraph, DualTimeSeries, DualTimeSeriesState, Graph};

// Static dual graphs
let dual = DualGraph::new(&left_source, &right_source)
    .split_ratio(0.5);  // 50/50 split
frame.render_widget(dual, area);

// Time-series dual graphs
let mut state = DualTimeSeriesState::with_ranges(
    100,
    (0.0, 100.0),
    (0.0, 100.0),
);
state.push(value1, value2);

let dual_ts = DualTimeSeries::new();
frame.render_stateful_widget(dual_ts, area, &mut state);
```

### 3. Multi-Series Overlays (`MultiGraph`, `MultiTimeSeries`)

Overlay multiple data series on a single graph with automatic style cycling and legend support.

```rust
use bgraph::{MultiGraph, MultiTimeSeries, MultiTimeSeriesState, Series, LegendPosition};

// Static multi-series
let multi = MultiGraph::new()
    .add_series(Series::new(&cpu_source).style(Style::default().fg(Color::Red)))
    .add_series(Series::new(&mem_source).style(Style::default().fg(Color::Blue)))
    .show_legend(true)
    .legend_position(LegendPosition::TopRight);
frame.render_widget(multi, area);

// Time-series multi-graph (e.g., 4 CPU cores)
let mut state = MultiTimeSeriesState::with_range(4, 100, 0.0, 100.0);
for i in 0..4 {
    state.set_label(i, format!("Core {}", i));
}

// Update each series
state.push(0, core0_usage);
state.push(1, core1_usage);
// ...

let multi_ts = MultiTimeSeries::new()
    .show_legend(true);
frame.render_stateful_widget(multi_ts, area, &mut state);
```

**Legend Positions:**
- `LegendPosition::TopRight` (default)
- `LegendPosition::TopLeft`
- `LegendPosition::BottomRight`
- `LegendPosition::BottomLeft`

### 4. Smooth RGB Color Interpolation

`ColorGradient` now uses linear RGB interpolation instead of nearest-neighbor selection, producing smoother heat-map effects.

```rust
let gradient = ColorGradient::new()
    .add_stop(0.0, Color::Blue)
    .add_stop(0.5, Color::Yellow)
    .add_stop(1.0, Color::Red);

// At 0.25, returns smooth interpolation between Blue and Yellow
let color = gradient.get_color(0.25);  // Now returns Color::Rgb(...)
```

---

## Breaking Changes

- None for v0.1.0.

---

## New Exports

```rust
// Time Series
pub use bgraph::{TimeSeries, TimeSeriesState};

// Dual Graphs
pub use bgraph::{DualGraph, DualTimeSeries, DualTimeSeriesState};

// Multi-Series
pub use bgraph::{Series, MultiGraph, MultiTimeSeries, MultiTimeSeriesState, LegendPosition};
```

---

## Performance Notes

- **TimeSeriesState** uses `VecDeque` for O(1) push/pop operations
- **MultiTimeSeriesState** maintains per-series buffers with shared Y-range calculation
- All StatefulWidget implementations avoid allocations during render

---

## Minimum Supported Rust Version

MSRV remains **1.74.0**.

---

## Test Results

- Run `cargo test --tests` for the current integration suite.

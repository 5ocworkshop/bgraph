<!-- <FILE>API.md</FILE> - <DESC>Formal API reference for bgraph</DESC> -->
<!-- <VERS>VERSION: 1.0.0</VERS> -->
<!-- <WCTX>bgraph: public API documentation</WCTX> -->
<!-- <CLOG>Initial formal API reference</CLOG> -->

# bgraph API Reference

This document describes the public API of the bgraph crate, including all
widgets, state types, enums, and helper functions. Each section includes a
short example and a brief description of what will happen when called.

## Table of Contents

- [Core Traits and Types](#core-traits-and-types)
- [Graph (Widget)](#graph-widget)
- [RenderMode](#rendermode)
- [GradientMode](#gradientmode)
- [ColorGradient](#colorgradient)
- [TimeSeriesState](#timeseriesstate)
- [TimeSeries (StatefulWidget)](#timeseries-statefulwidget)
- [DualGraph (Widget)](#dualgraph-widget)
- [DualTimeSeriesState](#dualtimeseriesstate)
- [DualTimeSeries (StatefulWidget)](#dualtimeseries-statefulwidget)
- [Series](#series)
- [MultiGraph (Widget)](#multigraph-widget)
- [LegendPosition](#legendposition)
- [MultiTimeSeriesState](#multitimeseriesstate)
- [MultiTimeSeries (StatefulWidget)](#multitimeseries-statefulwidget)
- [MiniGraph (Widget)](#minigraph-widget)
- [MiniTimeSeriesState](#minitimeseriesstate)
- [MiniTimeSeries (StatefulWidget)](#minitimeseries-statefulwidget)
- [Meter (Widget)](#meter-widget)
- [VerticalGauge (Widget)](#verticalgauge-widget)
- [BrailleVerticalGauge (Widget)](#brailleverticalgauge-widget)
- [Height Snapping Helpers](#height-snapping-helpers)
- [General Notes](#general-notes)

## Core Traits and Types

### DataSource

```rust
pub trait DataSource {
    fn sample(&self, x: f32) -> f32;
}
```

**What it does:** A `DataSource` supplies values for graphs. `x` is a normalized
position within the configured `x_range`.

**Example:**
```rust
struct SineWave;
impl DataSource for SineWave {
    fn sample(&self, x: f32) -> f32 {
        (x * 2.0 * std::f32::consts::PI).sin()
    }
}
```

### FnDataSource

```rust
use bgraph::FnDataSource;

let source = FnDataSource::new(|x| x.sin());
```

**What it does:** Wraps a closure so you can use it as a `DataSource`.

## Graph (Widget)

`Graph` renders a static data source using braille or block characters.

**Constructor and options:**

```rust
let graph = Graph::new(&source)
    .x_range(0.0, 1.0)
    .y_range(-1.0, 1.0)
    .style(Style::default().fg(Color::Cyan))
    .render_mode(RenderMode::Braille)
    .wave_char('█')
    .show_zero_line(true)
    .zero_line_style(Style::default().fg(Color::DarkGray))
    .gradient(ColorGradient::two_point(Color::Green, Color::Red))
    .gradient_mode(GradientMode::Value)
    .invert_y(false);
```

**What happens:**
- `x_range` and `y_range` define the sampling window and scaling.
- `render_mode` chooses Braille (default) or Block rendering.
- `gradient` + `gradient_mode` color the graph by value or by vertical position.
- `invert_y(true)` fills from top down instead of bottom up.

## RenderMode

```rust
pub enum RenderMode {
    Braille,
    Block,
}
```

**What it does:** Controls whether the graph renders with braille characters
or block characters.

## GradientMode

```rust
pub enum GradientMode {
    Value,
    Position,
}
```

**What it does:**
- `Value`: color based on the data value at each position (default).
- `Position`: color based on row position (top hot, bottom cool).

## ColorGradient

```rust
let gradient = ColorGradient::three_point(
    Color::Blue,
    Color::Yellow,
    Color::Red,
);
```

**What it does:** Maps normalized values (0.0-1.0) to colors with smooth RGB
interpolation. Stops are sorted automatically.

**API:**
- `new()` - empty gradient
- `two_point(start, end)`
- `three_point(start, mid, end)`
- `add_stop(position, color)` - position in [0.0, 1.0]
- `get_color(value)` - returns interpolated color
- `precompute()` - returns `[Color; 101]` for fast lookup

**Example (precompute):**
```rust
let table = gradient.precompute();
let color = table[75];
```

## TimeSeriesState

Holds ring-buffered time-series data for `TimeSeries` widgets.

```rust
let mut state = TimeSeriesState::with_range(100, 0.0, 100.0);
state.push(42.0);
```

**What happens:**
- `push` appends in O(1). If full, the oldest value is dropped.
- `with_range` fixes the y-range; `new` auto-scales by data.

**Key methods:**
- `new(capacity)`
- `with_range(capacity, y_min, y_max)`
- `push(value)` / `push_many(values)`
- `clear()`, `len()`, `is_empty()`, `capacity()`
- `y_range()` returns fixed range or auto-calculated range

## TimeSeries (StatefulWidget)

Renders a scrolling time series from `TimeSeriesState`.

```rust
let graph = TimeSeries::new()
    .style(Style::default().fg(Color::Cyan))
    .render_mode(RenderMode::Braille)
    .gradient(ColorGradient::two_point(Color::Green, Color::Red))
    .gradient_mode(GradientMode::Value)
    .show_zero_line(false);
```

**What happens:**
- Uses the `TimeSeriesState` buffer as a `DataSource`.
- Auto-scales Y-range unless fixed by the state.

## DualGraph (Widget)

Renders two static data sources side by side or stacked.

```rust
let dual = DualGraph::new(&left, &right)
    .split_direction(SplitDirection::Horizontal)
    .split_ratio(0.5)
    .gap(1)
    .x_range(0.0, 1.0)
    .y_range(0.0, 100.0)
    .render_mode(RenderMode::Braille);
```

**What happens:**
- The area is split into two sub-rects (left/right or top/bottom).
- `split_ratio` is clamped to 0.1-0.9 to keep both sides visible.

## DualTimeSeriesState

```rust
let mut state = DualTimeSeriesState::with_ranges(
    100,
    (0.0, 100.0),
    (0.0, 100.0),
);
state.push(10.0, 20.0);
```

**What happens:**
- Maintains two ring buffers with independent ranges.

## DualTimeSeries (StatefulWidget)

```rust
let dual = DualTimeSeries::new()
    .split_direction(SplitDirection::Vertical)
    .split_ratio(0.5)
    .gap(1)
    .render_mode(RenderMode::Braille);
```

**What happens:**
- Uses `DualTimeSeriesState` as two data sources.
- Renders them in a split layout.

## Series

Represents a single series for multi-graphs.

```rust
let series = Series::new(&source)
    .style(Style::default().fg(Color::Green))
    .gradient(ColorGradient::two_point(Color::Green, Color::Red))
    .label("CPU 0");
```

**What happens:**
- Wraps data + styling; labels appear in the legend.

## MultiGraph (Widget)

Overlays multiple `Series` in a single graph, optionally with a legend.

```rust
let graph = MultiGraph::new()
    .add_series(series0)
    .add_series(series1)
    .show_legend(true)
    .legend_position(LegendPosition::TopRight)
    .render_mode(RenderMode::Braille);
```

**What happens:**
- Series are rendered in order (later series on top).
- Legend is drawn if any series has a label.

## LegendPosition

```rust
pub enum LegendPosition {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}
```

**What it does:** Controls legend placement for multi-graphs.

## MultiTimeSeriesState

```rust
let mut state = MultiTimeSeriesState::with_range(4, 100, 0.0, 100.0);
state.set_label(0, "Core 0");
state.push(0, 42.0);
```

**What happens:**
- Maintains multiple `TimeSeriesState` buffers.
- `shared_y_range()` computes a global range for consistent scaling.

## MultiTimeSeries (StatefulWidget)

```rust
let widget = MultiTimeSeries::new()
    .show_legend(true)
    .legend_position(LegendPosition::TopRight)
    .render_mode(RenderMode::Braille);
```

**What happens:**
- Uses `MultiTimeSeriesState` to render multiple series with auto-styles.

## MiniGraph (Widget)

```rust
let data = [10.0, 20.0, 30.0];
let mini = MiniGraph::new(&data)
    .y_range(0.0, 100.0)
    .high_resolution(true);
```

**What happens:**
- Renders a single-row sparkline from a data slice.
- High-resolution mode uses 8 levels per cell.

## MiniTimeSeriesState

```rust
let mut state = MiniTimeSeriesState::with_range(50, 0.0, 100.0);
state.push(55.0);
```

**What happens:**
- Maintains a ring buffer for compact 1-row sparklines.
- `get(index)` returns an indexed value (0 = oldest).

## MiniTimeSeries (StatefulWidget)

```rust
let widget = MiniTimeSeries::new()
    .gradient(ColorGradient::two_point(Color::Green, Color::Red))
    .high_resolution(true)
    .idle_style(Style::default().fg(Color::DarkGray));
```

**What happens:**
- Renders the time-series buffer as a 1-row sparkline.
- If the buffer is shorter than the width, idle cells are shown on the left.

## Meter (Widget)

```rust
let meter = Meter::new(75)
    .gradient(ColorGradient::three_point(Color::Green, Color::Yellow, Color::Red))
    .show_percentage(true);
```

**What happens:**
- Renders a horizontal percentage bar with optional label.

## VerticalGauge (Widget)

```rust
let gauge = VerticalGauge::new(60)
    .gradient(ColorGradient::two_point(Color::Blue, Color::Red));
```

**What happens:**
- Renders a vertical filled bar from bottom to top.

## BrailleVerticalGauge (Widget)

```rust
let gauge = BrailleVerticalGauge::new(60)
    .high_resolution(true)
    .gradient(ColorGradient::two_point(Color::Blue, Color::Red));
```

**What happens:**
- Uses braille dot patterns for 4x or 8x vertical resolution.

## Height Snapping Helpers

```rust
let snapped = snap_height(12);
let area = snap_graph_area(area);
let snapped = snap_height_with_base(15, 8);
let area = snap_graph_area_with_base(area, 8);
```

**What happens:**
- These helpers adjust graph height to produce clean percentage divisions.

## General Notes

- Data sources should ideally return finite values. The renderer sanitizes
  non-finite values and guards against panics, but good inputs produce
  the best visuals.
- `split_ratio` for dual graphs is clamped to 0.1-0.9 to keep both sides visible.

<!-- <FILE>API.md</FILE> - <DESC>Formal API reference for bgraph</DESC> -->
<!-- <VERS>END OF VERSION: 1.0.0</VERS> -->

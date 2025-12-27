<!-- <FILE>HOWTO-DEMO.md</FILE> - <DESC>Demo usage guide</DESC> -->
<!-- <VERS>VERSION: 1.3.0</VERS> -->
<!-- <WCTX>bgraph: demo panel lineup</WCTX> -->
<!-- <CLOG>Aligned panel descriptions with current 7-panel demo</CLOG> -->

# bgraph Demo Guide

## Running the Demo

```bash
cargo run --example demo
```

## Keyboard Controls

| Key | Action |
|-----|--------|
| `←` / `→` | Navigate between panels |
| `A` | Toggle auto-advance mode |
| `Space` | Pause/resume animation |
| `D` | Toggle debug fill mode |
| `↑` / `↓` | Scroll btop panel (when active) |
| `Q` / `Esc` | Quit |

## Demo Panels

The demo cycles through 7 panels showcasing different bgraph widgets and configurations:

### Panel 0: CPU Overlaid
**Widget:** `MultiTimeSeries`

Four CPU cores rendered as overlapping time series on a single graph. Each core has a distinct color gradient. Demonstrates multi-series overlay with legend.

### Panel 1: CPU Stacked
**Widget:** `MultiTimeSeries` (stacked layout)

Same four CPU cores displayed in vertically stacked individual graphs. Shows how to use split layouts for comparing related metrics.

### Panel 2: Network Horizontal
**Widget:** `DualTimeSeries`

Network RX/TX displayed side-by-side in horizontal split. Demonstrates dual-graph layouts for bidirectional metrics.

### Panel 3: btop-style Dashboard (High Density)
**Widgets:** `MiniTimeSeries`, `TimeSeries`, `Meter`, `BrailleVerticalGauge`

Dense system monitor layout inspired by btop. Features:
- 20 CPU core sparklines in 2-column layout
- 4 memory category graphs (Used, Available, Cached, Free)
- Disk usage meters with used/free breakdown
- 9 vertical braille gauges (5 double-width, 4 single-width)

**Sparkline behavior:**
- Sparklines expand to the full column width.
- When the history buffer is shorter than the available width, the graph
  stretches the current samples to fill the space instead of leaving left-side
  padding. Once the buffer fills, it scrolls normally.

This panel demonstrates widget density and supports vertical scrolling on smaller terminals. Dwells 2x longer in auto-cycle mode.

### Panel 4: Network Vertical
**Widget:** `DualTimeSeries`

Network RX/TX displayed in vertical split (top/bottom). Alternative layout for the same dual-graph concept.

### Panel 5: Network Mirrored
**Widget:** `DualTimeSeries` (mirrored)

Network RX/TX with inverted Y-axis creating a mirrored visualization. TX graph grows downward, creating a symmetric display around a center axis.

### Panel 6: Gradient Mode Comparison
**Widgets:** `Graph` with different `GradientMode` settings

Side-by-side comparison of:
- **Value mode:** Color based on data value (higher = hotter)
- **Position mode:** Color based on Y position (top = hotter, btop-style)

## Widgets Demonstrated

| Widget | Description |
|--------|-------------|
| `TimeSeries` | Scrolling time-series graph with braille rendering |
| `MultiTimeSeries` | Multiple overlaid or stacked time series |
| `DualTimeSeries` | Two time series in split layout |
| `MiniTimeSeries` | Compact single-row sparkline |
| `Meter` | Horizontal progress bar with gradient |
| `BrailleVerticalGauge` | Vertical gauge using braille characters |
| `ColorGradient` | Smooth color interpolation for all widgets |

## Features Highlighted

- **Braille rendering:** 2x4 dot matrix per character cell for high resolution
- **Color gradients:** Smooth RGB interpolation with configurable stops
- **Gradient modes:** Value-based vs position-based coloring
- **High-resolution mode:** 8x vertical resolution for gauges
- **Ring buffer state:** Efficient scrolling data storage
- **Responsive layouts:** Adapts to terminal size

<!-- <FILE>HOWTO-DEMO.md</FILE> - <DESC>Demo usage guide</DESC> -->
<!-- <VERS>END OF VERSION: 1.3.0</VERS> -->

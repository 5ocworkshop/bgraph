// <FILE>src/classes/cls_color_gradient.rs</FILE> - <DESC>Color gradient for value-based coloring</DESC>
// <VERS>VERSION: 2.1.2</VERS>
// <WCTX>bgraph: demo refactoring</WCTX>
// <CLOG>Sanitize NaN stop positions before clamping</CLOG>

use ratatui::style::Color;

use crate::functions::interpolate_color;

/// Pre-computed gradient lookup table with 101 entries (0-100%).
///
/// This matches btop's approach for fast gradient lookups.
pub type GradientTable = [Color; 101];

/// Color gradient for value-based coloring
///
/// Maps data values to colors, creating heat-map effects like btop's CPU graphs.
///
/// # Example
/// ```rust
/// use bgraph::ColorGradient;
/// use ratatui::style::Color;
///
/// let gradient = ColorGradient::new()
///     .add_stop(0.0, Color::Green)      // Low values = green
///     .add_stop(0.5, Color::Yellow)     // Medium = yellow
///     .add_stop(1.0, Color::Red);       // High = red
/// ```
#[derive(Debug, Clone)]
pub struct ColorGradient {
    stops: Vec<(f32, Color)>,
}

impl ColorGradient {
    /// Create a new color gradient
    pub fn new() -> Self {
        Self { stops: Vec::new() }
    }

    /// Create a 3-point gradient (btop-style)
    ///
    /// This is the most common gradient pattern: start → mid → end,
    /// with the midpoint at 50%.
    ///
    /// # Example
    /// ```rust
    /// use bgraph::ColorGradient;
    /// use ratatui::style::Color;
    ///
    /// // CPU gradient: purple → cyan → green
    /// let cpu = ColorGradient::three_point(
    ///     Color::Rgb(189, 147, 249),  // start (0%)
    ///     Color::Rgb(139, 233, 253),  // mid (50%)
    ///     Color::Rgb(80, 250, 123),   // end (100%)
    /// );
    /// ```
    pub fn three_point(start: Color, mid: Color, end: Color) -> Self {
        Self::new()
            .add_stop(0.0, start)
            .add_stop(0.5, mid)
            .add_stop(1.0, end)
    }

    /// Create a 2-point gradient (simple start → end)
    ///
    /// # Example
    /// ```rust
    /// use bgraph::ColorGradient;
    /// use ratatui::style::Color;
    ///
    /// let simple = ColorGradient::two_point(
    ///     Color::Blue,   // start (0%)
    ///     Color::Red,    // end (100%)
    /// );
    /// ```
    pub fn two_point(start: Color, end: Color) -> Self {
        Self::new().add_stop(0.0, start).add_stop(1.0, end)
    }

    /// Pre-compute a 101-entry lookup table for fast access.
    ///
    /// This matches btop's approach where gradients are pre-computed
    /// as arrays indexed 0-100 (representing 0-100%).
    ///
    /// # Example
    /// ```rust
    /// use bgraph::ColorGradient;
    /// use ratatui::style::Color;
    ///
    /// let gradient = ColorGradient::three_point(
    ///     Color::Green,
    ///     Color::Yellow,
    ///     Color::Red,
    /// );
    /// let table = gradient.precompute();
    ///
    /// // Fast lookup by percentage
    /// let color_at_50_percent = table[50];
    /// let color_at_100_percent = table[100];
    /// ```
    pub fn precompute(&self) -> GradientTable {
        let mut table = [Color::White; 101];
        for (i, color) in table.iter_mut().enumerate() {
            *color = self.get_color(i as f32 / 100.0);
        }
        table
    }

    /// Add a color stop at a specific position (0.0-1.0)
    ///
    /// NaN positions are treated as 0.0. Stops are automatically sorted by position.
    pub fn add_stop(mut self, position: f32, color: Color) -> Self {
        let position = if position.is_finite() { position } else { 0.0 };
        self.stops.push((position.clamp(0.0, 1.0), color));
        // Use total_cmp for NaN-safe sorting (NaN sorts as greater than all values)
        self.stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        self
    }

    /// Get color for a normalized value (0.0-1.0)
    pub fn get_color(&self, value: f32) -> Color {
        let value = value.clamp(0.0, 1.0);

        if self.stops.is_empty() {
            return Color::White;
        }

        if self.stops.len() == 1 {
            return self.stops[0].1;
        }

        // Find the two stops we're between
        for window in self.stops.windows(2) {
            if let [lower, upper] = window {
                if value >= lower.0 && value <= upper.0 {
                    // Interpolate between colors using smooth RGB blending
                    return interpolate_color(lower.1, upper.1, lower.0, upper.0, value);
                }
            }
        }

        // Beyond last stop
        self.stops.last().unwrap().1
    }
}

impl Default for ColorGradient {
    fn default() -> Self {
        Self::new()
    }
}

// <FILE>src/classes/cls_color_gradient.rs</FILE> - <DESC>Color gradient for value-based coloring</DESC>
// <VERS>END OF VERSION: 2.1.2</VERS>

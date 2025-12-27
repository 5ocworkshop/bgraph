// <FILE>src/classes/cls_series.rs</FILE> - <DESC>Series definition for multi-series graphs</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph roadmap: Multi-series support</WCTX>
// <CLOG>Initial implementation of Series struct</CLOG>

use ratatui::style::{Color, Style};

use crate::classes::ColorGradient;
use crate::traits::DataSource;

/// A single series in a multi-series graph
///
/// Encapsulates a data source with associated styling for use in `MultiGraph`.
///
/// # Example
/// ```rust
/// use bgraph::{Series, FnDataSource};
/// use ratatui::style::{Color, Style};
///
/// let data = FnDataSource::new(|x| x.sin());
/// let series = Series::new(&data)
///     .style(Style::default().fg(Color::Red))
///     .label("Sine Wave");
/// ```
pub struct Series<'a> {
    pub(crate) data: &'a dyn DataSource,
    pub(crate) style: Style,
    pub(crate) gradient: Option<ColorGradient>,
    pub(crate) label: Option<String>,
}

impl<'a> Series<'a> {
    /// Create a new series with a data source
    pub fn new(data: &'a dyn DataSource) -> Self {
        Self {
            data,
            style: Style::default().fg(Color::White),
            gradient: None,
            label: None,
        }
    }

    /// Set the series style
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Set the series gradient for value-based coloring
    pub fn gradient(mut self, gradient: ColorGradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Set the series label (displayed in legend)
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

// <FILE>src/classes/cls_series.rs</FILE> - <DESC>Series definition for multi-series graphs</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>src/classes/cls_fn_data_source.rs</FILE> - <DESC>Function-based data source wrapper</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph OFPF refactor: Class extraction</WCTX>
// <CLOG>Extracted FnDataSource from graph.rs following OFPF conventions</CLOG>

use crate::traits::DataSource;

/// Function-based data source wrapper
///
/// Wraps a closure to implement the DataSource trait.
///
/// # Example
/// ```
/// use bgraph::{DataSource, FnDataSource};
///
/// let data = vec![1.0, 2.0, 3.0, 2.0, 1.0];
/// let source = FnDataSource::new(move |x| {
///     let idx = (x * (data.len() - 1) as f32) as usize;
///     data.get(idx).copied().unwrap_or(0.0)
/// });
/// ```
pub struct FnDataSource<F>
where
    F: Fn(f32) -> f32,
{
    func: F,
}

impl<F> FnDataSource<F>
where
    F: Fn(f32) -> f32,
{
    /// Create a new function-based data source
    pub fn new(func: F) -> Self {
        Self { func }
    }
}

impl<F> DataSource for FnDataSource<F>
where
    F: Fn(f32) -> f32,
{
    fn sample(&self, x: f32) -> f32 {
        (self.func)(x)
    }
}

// <FILE>src/classes/cls_fn_data_source.rs</FILE> - <DESC>Function-based data source wrapper</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

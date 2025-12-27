// <FILE>src/functions/fnc_sample.rs</FILE> - <DESC>Safe sampling helpers for DataSource</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph OFPF refactor: Safe sampling helpers</WCTX>
// <CLOG>Added panic-safe sampling with non-finite sanitation</CLOG>

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::functions::sanitize_value;
use crate::traits::DataSource;

/// Sample a data source safely. Panics are caught and non-finite values become 0.0.
pub(crate) fn sample_f32(data: &dyn DataSource, x: f32) -> f32 {
    let value = catch_unwind(AssertUnwindSafe(|| data.sample(x))).unwrap_or(0.0);
    sanitize_value(value)
}

// <FILE>src/functions/fnc_sample.rs</FILE> - <DESC>Safe sampling helpers for DataSource</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

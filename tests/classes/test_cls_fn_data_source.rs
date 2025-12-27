// <FILE>tests/classes/test_cls_fn_data_source.rs</FILE> - <DESC>Tests for FnDataSource</DESC>
// <VERS>VERSION: 1.0.1</VERS>
// <WCTX>bgraph: demo refactoring</WCTX>
// <CLOG>Fixed clippy warning - use array instead of vec</CLOG>

use bgraph::{DataSource, FnDataSource};

#[test]
fn test_fn_data_source_with_closure() {
    let source = FnDataSource::new(|x| x * 2.0);
    assert_eq!(source.sample(1.0), 2.0);
    assert_eq!(source.sample(0.5), 1.0);
    assert_eq!(source.sample(0.0), 0.0);
}

#[test]
fn test_fn_data_source_with_sine() {
    let source = FnDataSource::new(|x| (x * std::f32::consts::PI).sin());

    // sin(0) = 0
    assert!((source.sample(0.0) - 0.0).abs() < 0.0001);

    // sin(π/2) = 1
    assert!((source.sample(0.5) - 1.0).abs() < 0.0001);

    // sin(π) ≈ 0
    assert!((source.sample(1.0) - 0.0).abs() < 0.0001);
}

#[test]
fn test_fn_data_source_with_captured_data() {
    let data = [1.0, 2.0, 3.0, 4.0, 5.0];
    let source = FnDataSource::new(move |x| {
        let idx = (x * (data.len() - 1) as f32) as usize;
        data.get(idx).copied().unwrap_or(0.0)
    });

    assert_eq!(source.sample(0.0), 1.0);
    assert_eq!(source.sample(0.25), 2.0);
    assert_eq!(source.sample(0.5), 3.0);
    assert_eq!(source.sample(0.75), 4.0);
    assert_eq!(source.sample(1.0), 5.0);
}

#[test]
fn test_fn_data_source_negative_values() {
    let source = FnDataSource::new(|x| x - 0.5);
    assert_eq!(source.sample(0.0), -0.5);
    assert_eq!(source.sample(0.5), 0.0);
    assert_eq!(source.sample(1.0), 0.5);
}

#[test]
fn test_fn_data_source_constant() {
    let source = FnDataSource::new(|_| 42.0);
    assert_eq!(source.sample(0.0), 42.0);
    assert_eq!(source.sample(0.5), 42.0);
    assert_eq!(source.sample(1.0), 42.0);
}

// <FILE>tests/classes/test_cls_fn_data_source.rs</FILE> - <DESC>Tests for FnDataSource</DESC>
// <VERS>END OF VERSION: 1.0.1</VERS>

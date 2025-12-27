// <FILE>tests/classes/test_cls_multi_graph.rs</FILE> - <DESC>Tests for MultiGraph widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: multi-series legend layout</WCTX>
// <CLOG>Initial legend placement tests for MultiGraph</CLOG>

use bgraph::{DataSource, LegendPosition, MultiGraph, RenderMode, Series};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

struct ConstantData(f32);

impl DataSource for ConstantData {
    fn sample(&self, _x: f32) -> f32 {
        self.0
    }
}

#[test]
fn test_multi_graph_legend_top_right() {
    let data = ConstantData(0.5);
    let graph = MultiGraph::new()
        .add_series(Series::new(&data).label("CPU"))
        .render_mode(RenderMode::Block)
        .show_legend(true)
        .legend_position(LegendPosition::TopRight)
        .y_range(0.0, 1.0);

    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    // label width 3 -> legend width 6; graph width 3; legend starts at x=4
    let symbol = buf.cell((4, 0)).unwrap().symbol();
    assert_eq!(symbol, "*");
}

#[test]
fn test_multi_graph_legend_top_left() {
    let data = ConstantData(0.5);
    let graph = MultiGraph::new()
        .add_series(Series::new(&data).label("CPU"))
        .render_mode(RenderMode::Block)
        .show_legend(true)
        .legend_position(LegendPosition::TopLeft)
        .y_range(0.0, 1.0);

    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    let symbol = buf.cell((0, 0)).unwrap().symbol();
    assert_eq!(symbol, "*");
}

// <FILE>tests/classes/test_cls_multi_graph.rs</FILE> - <DESC>Tests for MultiGraph widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

// <FILE>tests/classes/test_cls_dual_graph.rs</FILE> - <DESC>Tests for DualGraph widget</DESC>
// <VERS>VERSION: 1.0.0</VERS>
// <WCTX>bgraph: dual graph layout</WCTX>
// <CLOG>Initial layout tests for DualGraph</CLOG>

use bgraph::{DataSource, DualGraph, RenderMode, SplitDirection};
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
fn test_dual_graph_horizontal_split_renders_both() {
    let left = ConstantData(1.0);
    let right = ConstantData(0.0);

    let graph = DualGraph::new(&left, &right)
        .x_range(0.0, 1.0)
        .y_range(0.0, 1.0)
        .render_mode(RenderMode::Block)
        .split_direction(SplitDirection::Horizontal)
        .split_ratio(0.5)
        .gap(1);

    let area = Rect::new(0, 0, 6, 3);
    let mut buf = Buffer::empty(area);
    graph.render(area, &mut buf);

    let left_symbol = buf.cell((0, 0)).unwrap().symbol();
    let right_symbol = buf.cell((3, 2)).unwrap().symbol();

    assert_eq!(left_symbol, "█");
    assert_eq!(right_symbol, "█");
}

// <FILE>tests/classes/test_cls_dual_graph.rs</FILE> - <DESC>Tests for DualGraph widget</DESC>
// <VERS>END OF VERSION: 1.0.0</VERS>

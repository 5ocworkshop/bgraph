// <FILE>examples/demo/panels/fnc_render_btop.rs</FILE> - <DESC>btop-style panel renderer</DESC>
// <VERS>VERSION: 1.6.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Reuse scratch buffer to avoid per-frame sparkline allocations</CLOG>

//! Panel 6: btop-style dense information display.
//!
//! Renders CPU sparklines, memory graphs, disk meters, and vertical gauges
//! in the exact layout from the original demo_btop.rs.
//! Supports vertical scrolling when terminal height is insufficient.

use bgraph::{
    BrailleVerticalGauge, ColorGradient, GradientMode, Meter, MiniGraph, MiniTimeSeries, TimeSeries,
};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget,
    Widget,
};
use ratatui::Frame;

/// Total virtual content height for btop layout.
const BTOP_CONTENT_HEIGHT: u16 = 31; // CPU(13) + bottom(18)

use crate::cls_simulation::Simulation;
use crate::gradients::{Gradients, BTOP_MAIN_FG};
use crate::render::render_debug_fill;

/// Render the btop-style panel.
pub fn render(
    f: &mut Frame,
    area: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    debug_fill: bool,
) {
    let title = Line::from(vec![
        Span::styled(
            " btop-style ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled("MiniTimeSeries", Style::default().fg(Color::Green)),
        Span::styled(" + ", Style::default().fg(Color::DarkGray)),
        Span::styled("TimeSeries", Style::default().fg(Color::Cyan)),
        Span::styled(" + ", Style::default().fg(Color::DarkGray)),
        Span::styled("Meter", Style::default().fg(Color::Yellow)),
        Span::styled(" + ", Style::default().fg(Color::DarkGray)),
        Span::styled("BrailleVerticalGauge", Style::default().fg(Color::Magenta)),
    ]);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if debug_fill {
        render_debug_fill(f, inner, Color::Magenta);
        return;
    }

    // Minimum width check (can't scroll horizontally)
    if inner.width < 40 {
        f.render_widget(Paragraph::new("Terminal too narrow").fg(Color::Red), inner);
        return;
    }

    // Calculate if scrolling is needed
    let content_height = BTOP_CONTENT_HEIGHT + 2; // +2 for header/footer
    let needs_scroll = inner.height < content_height;
    let max_scroll = if needs_scroll {
        content_height.saturating_sub(inner.height)
    } else {
        0
    };

    // Clamp scroll position
    sim.btop_scroll = sim.btop_scroll.min(max_scroll);
    let scroll = sim.btop_scroll;

    // Header: describe the demo (always visible at top)
    f.render_widget(
        Paragraph::new(" Dense system monitor layout demonstrating widget density")
            .fg(Color::DarkGray),
        Rect::new(
            inner.x,
            inner.y,
            inner.width.saturating_sub(if needs_scroll { 2 } else { 0 }),
            1,
        ),
    );

    // Footer: list capabilities (always visible at bottom)
    let footer_y = inner.y + inner.height - 1;
    f.render_widget(
        Paragraph::new(" ▸ 20-core sparklines ▸ 4 memory graphs ▸ disk meters ▸ 9 vertical gauges")
            .fg(Color::DarkGray),
        Rect::new(
            inner.x,
            footer_y,
            inner.width.saturating_sub(if needs_scroll { 2 } else { 0 }),
            1,
        ),
    );

    // Content area (between header and footer)
    let content_w = if needs_scroll {
        inner.width.saturating_sub(2)
    } else {
        inner.width
    };
    let content = Rect::new(
        inner.x,
        inner.y + 1,
        content_w,
        inner.height.saturating_sub(2),
    );

    // Render scrollbar if needed
    if needs_scroll {
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("▲"))
            .end_symbol(Some("▼"))
            .track_symbol(Some("│"))
            .thumb_symbol("█");

        let mut scrollbar_state =
            ScrollbarState::new(max_scroll as usize).position(scroll as usize);

        let scrollbar_area = Rect::new(
            inner.x + inner.width - 1,
            inner.y + 1,
            1,
            inner.height.saturating_sub(2),
        );
        f.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);

        // Show scroll hint
        f.render_widget(
            Paragraph::new(format!("↑↓{}/{}", scroll + 1, max_scroll + 1)).fg(Color::DarkGray),
            Rect::new(inner.x + inner.width - 8, inner.y, 7, 1),
        );
    }

    // Render content with scroll offset
    render_content(f, content, sim, gradients, scroll);
}

/// Render the scrollable content area.
fn render_content(
    f: &mut Frame,
    content: Rect,
    sim: &mut Simulation,
    gradients: &Gradients,
    scroll: u16,
) {
    // Virtual layout (what we'd render with infinite height):
    // Row 0-12: CPU box (13 rows)
    // Row 13-30: Bottom section (mem on left, disk+gauges on right)

    // CPU box: rows 0-12
    let cpu_virtual_y = 0i32;
    let cpu_h = 13u16;
    if let Some(cpu_box) = clip_rect(content, cpu_virtual_y, cpu_h, scroll) {
        render_cpu_box(f, cpu_box, sim, gradients);
    }

    // Bottom section starts at virtual row 13
    let bottom_virtual_y = 13i32;
    let bottom_h = 18u16;

    // Memory box: left side
    let mem_w = 36.min(content.width);
    if let Some(mem_box) = clip_rect(content, bottom_virtual_y, bottom_h, scroll) {
        let mem_box = Rect::new(
            mem_box.x,
            mem_box.y,
            mem_w.min(mem_box.width),
            mem_box.height,
        );
        render_mem_box(f, mem_box, sim, gradients);
    }

    // Right side: disk + gauges stacked
    let right_x = content.x + 37;
    if right_x < content.x + content.width {
        let right_w = content.width.saturating_sub(37).min(35);

        // Disk box: virtual rows 13-22
        if let Some(disk_box) = clip_rect(content, bottom_virtual_y, 10, scroll) {
            let disk_box = Rect::new(right_x, disk_box.y, right_w, disk_box.height.min(10));
            render_disk_box(f, disk_box, sim, gradients);
        }

        // Gauges box: virtual rows 23-30 (aligned with bottom of memory)
        let gauges_virtual_y = 23i32;
        if let Some(gauges_box) = clip_rect(content, gauges_virtual_y, 8, scroll) {
            let gauges_box = Rect::new(right_x, gauges_box.y, right_w, gauges_box.height.min(8));
            if gauges_box.height >= 3 {
                render_gauges_box(f, gauges_box, sim, gradients);
            }
        }
    }
}

/// Clip a virtual rect to the visible viewport.
/// Returns None if the rect is entirely outside the viewport.
fn clip_rect(viewport: Rect, virtual_y: i32, height: u16, scroll: u16) -> Option<Rect> {
    let scroll = scroll as i32;
    let viewport_top = 0i32;
    let viewport_bottom = viewport.height as i32;

    let rect_top = virtual_y - scroll;
    let rect_bottom = rect_top + height as i32;

    // Entirely above viewport
    if rect_bottom <= viewport_top {
        return None;
    }
    // Entirely below viewport
    if rect_top >= viewport_bottom {
        return None;
    }

    // Clip to viewport
    let clipped_top = rect_top.max(viewport_top);
    let clipped_bottom = rect_bottom.min(viewport_bottom);
    let clipped_height = (clipped_bottom - clipped_top) as u16;

    Some(Rect::new(
        viewport.x,
        viewport.y + clipped_top as u16,
        viewport.width,
        clipped_height,
    ))
}

/// Render CPU box with sparklines.
fn render_cpu_box(f: &mut Frame, area: Rect, sim: &mut Simulation, gradients: &Gradients) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" CPU ")
        .fg(Color::Cyan);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width < 16 || inner.height < 3 {
        return;
    }

    let Simulation {
        btop_cores,
        btop_spark_scratch,
        ..
    } = sim;

    // Overall CPU meter at top
    let avg: f32 = btop_cores
        .iter()
        .filter_map(|s| s.iter().last().copied())
        .sum::<f32>()
        / btop_cores.len() as f32;

    f.render_widget(
        Paragraph::new("CPU ").fg(BTOP_MAIN_FG).bold(),
        Rect::new(inner.x, inner.y, 4, 1),
    );

    let meter_w = inner.width.saturating_sub(10);
    if meter_w > 0 {
        Meter::new(avg as u8)
            .gradient(gradients.btop_cpu.clone())
            .render(Rect::new(inner.x + 4, inner.y, meter_w, 1), f.buffer_mut());
    }

    f.render_widget(
        Paragraph::new(format!("{:>2.0}", avg)).fg(gradients.btop_cpu.get_color(avg / 100.0)),
        Rect::new(inner.x + inner.width - 4, inner.y, 2, 1),
    );
    f.render_widget(
        Paragraph::new("%").fg(BTOP_MAIN_FG),
        Rect::new(inner.x + inner.width - 2, inner.y, 1, 1),
    );

    // 2 columns of cores
    let col_width = inner.width / 2;
    let cores_per_col = 10;
    let core_start_y = inner.y + 1;

    for (i, state) in btop_cores.iter_mut().enumerate() {
        let col = i / cores_per_col;
        let row = i % cores_per_col;
        if row >= (inner.height - 1) as usize {
            continue;
        }

        let x = inner.x + col as u16 * col_width;
        let y = core_start_y + row as u16;
        let val = state.iter().last().copied().unwrap_or(0.0);

        // "C0 " label
        f.render_widget(
            Paragraph::new(format!("C{:<2}", i)).fg(BTOP_MAIN_FG).bold(),
            Rect::new(x, y, 3, 1),
        );

        // Sparkline (8x resolution, consistent fill)
        let spark_w = col_width.saturating_sub(9);
        if spark_w > 0 {
            if (state.len() as u16) < spark_w {
                btop_spark_scratch.clear();
                btop_spark_scratch.extend(state.iter().copied());
                MiniGraph::new(btop_spark_scratch.as_slice())
                    .y_range(0.0, 100.0)
                    .gradient(gradients.btop_cpu.clone())
                    .high_resolution(true)
                    .render(Rect::new(x + 3, y, spark_w, 1), f.buffer_mut());
            } else {
                MiniTimeSeries::new()
                    .gradient(gradients.btop_cpu.clone())
                    .high_resolution(true)
                    .render(Rect::new(x + 3, y, spark_w, 1), f.buffer_mut(), state);
            }
        }

        // Percentage
        f.render_widget(
            Paragraph::new(format!("{:>2.0}", val)).fg(gradients.btop_cpu.get_color(val / 100.0)),
            Rect::new(x + col_width - 4, y, 2, 1),
        );
        f.render_widget(
            Paragraph::new("%").fg(BTOP_MAIN_FG),
            Rect::new(x + col_width - 2, y, 1, 1),
        );
    }
}

/// Render memory box with graphs.
fn render_mem_box(f: &mut Frame, area: Rect, sim: &mut Simulation, gradients: &Gradients) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" mem ")
        .fg(Color::Rgb(0x26, 0xc5, 0xff));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 8 || inner.width < 20 {
        return;
    }

    let mut y = inner.y;
    let graph_h = 2u16;
    let m = &sim.btop_mem_values;

    // "Total:" header line
    f.render_widget(
        Paragraph::new("Total:").fg(BTOP_MAIN_FG).bold(),
        Rect::new(inner.x, y, 6, 1),
    );
    f.render_widget(
        Paragraph::new(format!("{:.1} GiB", m.total_gb)).fg(BTOP_MAIN_FG),
        Rect::new(inner.x + inner.width - 10, y, 10, 1),
    );
    y += 1;

    // Pre-compute percentages
    let used_pct = m.pct(m.used_gb);
    let available_pct = m.pct(m.available_gb);
    let cached_pct = m.pct(m.cached_gb);
    let free_pct = m.pct(m.free_gb);

    // Memory items: Used, Available, Cached, Free
    let items = [
        (
            "Used",
            m.used_gb,
            used_pct,
            &mut sim.btop_mem_used,
            &gradients.btop_mem_used,
        ),
        (
            "Available",
            m.available_gb,
            available_pct,
            &mut sim.btop_mem_available,
            &gradients.btop_mem_available,
        ),
        (
            "Cached",
            m.cached_gb,
            cached_pct,
            &mut sim.btop_mem_cached,
            &gradients.btop_mem_cached,
        ),
        (
            "Free",
            m.free_gb,
            free_pct,
            &mut sim.btop_mem_free,
            &gradients.btop_mem_free,
        ),
    ];

    for (name, gb, pct, state, grad) in items {
        if y + graph_h + 1 >= inner.y + inner.height - 3 {
            break;
        }

        // Title line
        f.render_widget(
            Paragraph::new(format!("{}:", name)).fg(grad.get_color(0.8)),
            Rect::new(inner.x, y, name.len() as u16 + 1, 1),
        );
        f.render_widget(
            Paragraph::new(format!("{:.1} GiB", gb)).fg(BTOP_MAIN_FG),
            Rect::new(inner.x + inner.width - 10, y, 10, 1),
        );
        y += 1;

        // Graph (2 rows, Position mode)
        let graph_w = inner.width.saturating_sub(5);
        if graph_w > 0 {
            let graph = TimeSeries::new()
                .gradient(grad.clone())
                .gradient_mode(GradientMode::Position);
            StatefulWidget::render(
                graph,
                Rect::new(inner.x, y, graph_w, graph_h),
                f.buffer_mut(),
                state,
            );
        }
        f.render_widget(
            Paragraph::new(format!("{:>2}%", pct)).fg(grad.get_color(pct as f32 / 100.0)),
            Rect::new(inner.x + inner.width - 4, y, 4, 1),
        );
        y += graph_h;
    }

    // Swap section
    if y + 3 <= inner.y + inner.height {
        f.render_widget(
            Paragraph::new("Swap:").fg(BTOP_MAIN_FG).bold(),
            Rect::new(inner.x, y, 5, 1),
        );
        f.render_widget(
            Paragraph::new(format!("{:.1} GiB", m.swap_total_gb)).fg(BTOP_MAIN_FG),
            Rect::new(inner.x + inner.width - 10, y, 10, 1),
        );
        y += 1;

        // Swap Used
        let swap_pct = m.swap_pct();
        f.render_widget(
            Paragraph::new("Used").fg(gradients.btop_mem_used.get_color(0.8)),
            Rect::new(inner.x, y, 4, 1),
        );
        let meter_w = inner.width.saturating_sub(15);
        if meter_w > 0 {
            Meter::new(swap_pct)
                .gradient(gradients.btop_mem_used.clone())
                .render(Rect::new(inner.x + 5, y, meter_w, 1), f.buffer_mut());
        }
        f.render_widget(
            Paragraph::new(format!("{:.1} GiB", m.swap_used_gb)).fg(BTOP_MAIN_FG),
            Rect::new(inner.x + inner.width - 9, y, 9, 1),
        );
        y += 1;

        // Swap Free
        if y < inner.y + inner.height {
            let swap_free = m.swap_total_gb - m.swap_used_gb;
            let swap_free_pct = m.swap_free_pct();
            f.render_widget(
                Paragraph::new("Free").fg(gradients.btop_mem_free.get_color(0.8)),
                Rect::new(inner.x, y, 4, 1),
            );
            if meter_w > 0 {
                Meter::new(swap_free_pct)
                    .gradient(gradients.btop_mem_free.clone())
                    .render(Rect::new(inner.x + 5, y, meter_w, 1), f.buffer_mut());
            }
            f.render_widget(
                Paragraph::new(format!("{:.1} GiB", swap_free)).fg(BTOP_MAIN_FG),
                Rect::new(inner.x + inner.width - 9, y, 9, 1),
            );
        }
    }
}

/// Render disk box with meters.
fn render_disk_box(f: &mut Frame, area: Rect, sim: &Simulation, gradients: &Gradients) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" disks ")
        .fg(Color::Yellow);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 || inner.width < 15 {
        return;
    }

    let mut y = inner.y;
    for disk in &sim.btop_disks {
        if y + 3 > inner.y + inner.height {
            break;
        }

        // Header: disk name + total size
        let total_str = format_size(disk.total_gb);
        f.render_widget(
            Paragraph::new(disk.name.clone()).fg(BTOP_MAIN_FG).bold(),
            Rect::new(inner.x, y, inner.width - total_str.len() as u16 - 1, 1),
        );
        f.render_widget(
            Paragraph::new(total_str).fg(BTOP_MAIN_FG),
            Rect::new(inner.x + inner.width - 6, y, 6, 1),
        );
        y += 1;

        // Used line
        let pct = disk.used_pct();
        f.render_widget(
            Paragraph::new(format!(" Used:{:>3}%", pct)).fg(Color::Rgb(255, 215, 0)),
            Rect::new(inner.x, y, 10, 1),
        );
        let meter_w = inner.width.saturating_sub(18);
        if meter_w > 0 {
            Meter::new(pct)
                .gradient(gradients.btop_disk_used.clone())
                .render(Rect::new(inner.x + 11, y, meter_w, 1), f.buffer_mut());
        }
        f.render_widget(
            Paragraph::new(format!("{:>5}", format_size(disk.used_gb))).fg(Color::Rgb(255, 215, 0)),
            Rect::new(inner.x + inner.width - 6, y, 6, 1),
        );
        y += 1;

        // Free line
        let free_pct = disk.free_pct();
        f.render_widget(
            Paragraph::new(format!(" Free:{:>3}%", free_pct)).fg(Color::Rgb(0, 215, 255)),
            Rect::new(inner.x, y, 10, 1),
        );
        if meter_w > 0 {
            Meter::new(free_pct)
                .gradient(gradients.btop_disk_free.clone())
                .render(Rect::new(inner.x + 11, y, meter_w, 1), f.buffer_mut());
        }
        f.render_widget(
            Paragraph::new(format!("{:>5}", format_size(disk.free_gb())))
                .fg(Color::Rgb(0, 215, 255)),
            Rect::new(inner.x + inner.width - 6, y, 6, 1),
        );
        y += 2;
    }
}

/// Render gauges box with vertical braille gauges.
fn render_gauges_box(f: &mut Frame, area: Rect, sim: &Simulation, _gradients: &Gradients) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" gauges ")
        .fg(Color::Magenta);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 2 || inner.width < 20 {
        return;
    }

    // Double-width gauges (purple/magenta)
    let double_grad = ColorGradient::three_point(
        Color::Rgb(0x2e, 0x1a, 0x47),
        Color::Rgb(0x9b, 0x59, 0xb6),
        Color::Rgb(0xe9, 0x1e, 0x63),
    );

    // Single-width gauges (cyan/teal)
    let single_grad = ColorGradient::three_point(
        Color::Rgb(0x0d, 0x47, 0x47),
        Color::Rgb(0x00, 0x96, 0x88),
        Color::Rgb(0x1d, 0xe9, 0xb6),
    );

    let double_count = 5.min(sim.btop_cores.len());
    let single_count = 4.min(sim.btop_cores.len().saturating_sub(double_count));

    let mut x = inner.x;

    // Double-width gauges
    for i in 0..double_count {
        if x + 2 > inner.x + inner.width {
            break;
        }
        let val = sim.btop_cores[i].iter().last().copied().unwrap_or(0.0) as u8;

        f.render_widget(
            Paragraph::new(format!("{}", i)).fg(BTOP_MAIN_FG),
            Rect::new(x, inner.y, 2, 1),
        );

        BrailleVerticalGauge::new(val)
            .gradient(double_grad.clone())
            .high_resolution(true)
            .render(
                Rect::new(x, inner.y + 1, 2, inner.height - 1),
                f.buffer_mut(),
            );

        x += 4;
    }

    x += 1; // Separator

    // Single-width gauges
    for i in 0..single_count {
        if x + 1 > inner.x + inner.width {
            break;
        }
        let core_idx = double_count + i;
        let val = sim.btop_cores[core_idx]
            .iter()
            .last()
            .copied()
            .unwrap_or(0.0) as u8;

        f.render_widget(
            Paragraph::new(format!("{}", core_idx)).fg(BTOP_MAIN_FG),
            Rect::new(x, inner.y, 2, 1),
        );

        BrailleVerticalGauge::new(val)
            .gradient(single_grad.clone())
            .high_resolution(true)
            .render(
                Rect::new(x, inner.y + 1, 1, inner.height - 1),
                f.buffer_mut(),
            );

        x += 3;
    }
}

fn format_size(gb: f32) -> String {
    if gb >= 1000.0 {
        format!("{:.1}T", gb / 1000.0)
    } else if gb >= 100.0 {
        format!("{:.0}G", gb)
    } else {
        format!("{:.1}G", gb)
    }
}

// <FILE>examples/demo/panels/fnc_render_btop.rs</FILE> - <DESC>btop-style panel renderer</DESC>
// <VERS>END OF VERSION: 1.5.0</VERS>

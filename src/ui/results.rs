use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::{Block, Borders, Paragraph, Tabs},
    text::{Line, Span},
};
use crate::types::*;
use super::panel_border_style;

/// 生成水平滚动条字符串，如 "██░░░░░░"
fn scrollbar(pos: usize, viewport: usize, total: usize, bar_width: usize) -> String {
    if total <= viewport {
        return String::new();
    }
    let max_scroll = total.saturating_sub(viewport);
    let filled = if max_scroll > 0 {
        ((pos as f64 / max_scroll as f64) * (bar_width - 1) as f64).round() as usize
    } else {
        0
    };
    let filled = filled.min(bar_width.saturating_sub(1));
    let mut bar = String::with_capacity(bar_width + 2);
    bar.push('[');
    for i in 0..bar_width.saturating_sub(1) {
        bar.push(if i <= filled { '█' } else { '░' });
    }
    bar.push(']');
    bar
}

fn scrollbar_style() -> Style {
    Style::default().fg(Color::Cyan)
}

fn track_style() -> Style {
    Style::default().fg(Color::Blue)
}

pub fn render_results(frame: &mut Frame, area: Rect, results: &ResultsState, is_active: bool) {
    let border_style = panel_border_style(is_active);

    let block = Block::default()
        .title(" Results ")
        .borders(Borders::ALL)
        .border_style(border_style);

    if results.tabs.is_empty() {
        let paragraph = Paragraph::new(Line::from(Span::styled(
            " Run a query to see results",
            Style::default().fg(Color::DarkGray),
        )))
        .block(block);
        frame.render_widget(paragraph, area);
        return;
    }

    let active_tab = &results.tabs[results.active_tab];
    let inner = block.inner(area);

    let tab_titles: Vec<Line> = results
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            if i == results.active_tab {
                Line::from(Span::styled(
                    format!(" {} ", tab.title),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ))
            } else {
                Line::from(Span::styled(
                    format!(" {} ", tab.title),
                    Style::default().fg(Color::DarkGray),
                ))
            }
        })
        .collect();

    let tabs_area = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    };

    let table_area = Rect {
        x: inner.x,
        y: inner.y + 1,
        width: inner.width,
        height: inner.height.saturating_sub(2),
    };

    let status_area = Rect {
        x: inner.x,
        y: inner.y + inner.height.saturating_sub(1),
        width: inner.width,
        height: 1,
    };

    let tabs_widget = Tabs::new(tab_titles)
        .select(results.active_tab)
        .style(Style::default());
    frame.render_widget(tabs_widget, tabs_area);

    if !active_tab.columns.is_empty() {
        let visible_col_count = table_area.width as usize;
        let visible_row_count = table_area.height as usize;

        let start_col = active_tab.scroll_x as usize;
        let start_row = active_tab.scroll_y as usize;

        let has_vscroll = active_tab.rows.len() > visible_row_count.saturating_sub(2);
        let col_width = if has_vscroll { visible_col_count.saturating_sub(3) } else { visible_col_count };

        let header_spans: Vec<Span> = active_tab.columns
            .iter()
            .skip(start_col)
            .take(col_width)
            .map(|c| {
                let display = if c.name.len() > 12 {
                    format!("{}..", &c.name[..10])
                } else {
                    c.name.clone()
                };
                Span::styled(
                    format!(" {:<12}", display),
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                )
            })
            .collect();

        let mut table_lines: Vec<Line> = Vec::new();

        // 表头行 + 滚动条顶端
        {
            let mut spans = header_spans;
            if has_vscroll {
                spans.push(Span::raw("  "));
                spans.push(Span::styled("┐", scrollbar_style()));
            }
            table_lines.push(Line::from(spans));
        }

        {
            let mut spans = vec![Span::styled(
                " ".repeat(col_width * 14),
                Style::default().fg(Color::DarkGray),
            )];
            if has_vscroll {
                spans.push(Span::raw("  "));
                spans.push(Span::styled("│", track_style()));
            }
            table_lines.push(Line::from(spans));
        }

        let total_rows = active_tab.rows.len();
        let view_rows = visible_row_count.saturating_sub(2);
        let max_scroll_y = total_rows.saturating_sub(view_rows);

        for (vis_idx, row) in active_tab.rows.iter().skip(start_row).take(view_rows).enumerate() {
            let mut row_spans: Vec<Span> = row
                .iter()
                .skip(start_col)
                .take(col_width)
                .map(|val| {
                    let display = if val.len() > 14 {
                        format!("{}..", &val[..12])
                    } else {
                        val.clone()
                    };
                    Span::raw(format!(" {:<12}", display))
                })
                .collect();

            if has_vscroll {
                row_spans.push(Span::raw("  "));
                if view_rows > 1 && max_scroll_y > 0 {
                    let thumb_pos = (start_row as f64 / max_scroll_y as f64 * (view_rows - 1) as f64).round() as usize;
                    let (ch, style) = if vis_idx == thumb_pos {
                        ('█', scrollbar_style())
                    } else {
                        ('│', track_style())
                    };
                    row_spans.push(Span::styled(ch.to_string(), style));
                } else {
                    row_spans.push(Span::styled("│", track_style()));
                }
            }

            table_lines.push(Line::from(row_spans));
        }

        for _ in table_lines.len()..visible_row_count {
            let mut spans = vec![Span::raw("")];
            if has_vscroll {
                spans.push(Span::raw("  "));
                spans.push(Span::styled("│", track_style()));
            }
            table_lines.push(Line::from(spans));
        }

        let table_paragraph = Paragraph::new(table_lines);
        frame.render_widget(table_paragraph, table_area);

        let col_total = active_tab.columns.len();
        let v_bar = if has_vscroll {
            scrollbar(start_row, view_rows, total_rows, 8)
        } else {
            String::new()
        };
        let h_bar = if col_total > col_width {
            scrollbar(start_col, col_width, col_total, 6)
        } else {
            String::new()
        };

        let mut status_parts = Vec::new();
        if !v_bar.is_empty() {
            status_parts.push(format!("V: {}", v_bar));
        }
        if !h_bar.is_empty() {
            status_parts.push(format!("H: {}", h_bar));
        }
        status_parts.push(format!(
            "rows {}..{} of {}",
            start_row + 1,
            (start_row + view_rows).min(total_rows),
            total_rows,
        ));

        let status_text = format!("{}  {}", active_tab.status_msg, status_parts.join("  "));
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(status_text, scrollbar_style()))),
            status_area,
        );

    } else {
        let msg = Paragraph::new(Line::from(Span::styled(
            &active_tab.status_msg,
            Style::default().fg(Color::Green),
        )));
        frame.render_widget(msg, table_area);
    }

    frame.render_widget(block, area);
}

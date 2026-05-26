use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::{Block, Borders, Paragraph, Tabs},
    text::{Line, Span},
};
use crate::types::*;
use super::panel_border_style;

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

        let header_spans: Vec<Span> = active_tab.columns
            .iter()
            .skip(start_col)
            .take(visible_col_count)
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

        table_lines.push(Line::from(header_spans));
        table_lines.push(Line::from(Span::styled(
            " ".repeat(table_area.width as usize),
            Style::default().fg(Color::DarkGray),
        )));

        for row in active_tab.rows.iter().skip(start_row).take(visible_row_count - 2) {
            let row_spans: Vec<Span> = row
                .iter()
                .skip(start_col)
                .take(visible_col_count)
                .map(|val| {
                    let display = if val.len() > 14 {
                        format!("{}..", &val[..12])
                    } else {
                        val.clone()
                    };
                    Span::raw(format!(" {:<12}", display))
                })
                .collect();
            table_lines.push(Line::from(row_spans));
        }

        let table_paragraph = Paragraph::new(table_lines);
        frame.render_widget(table_paragraph, table_area);

        let status_text = format!(
            "{} | rows {}..{} of {}",
            active_tab.status_msg,
            start_row + 1,
            start_row + visible_row_count.saturating_sub(2),
            active_tab.rows.len(),
        );
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(status_text, Style::default().fg(Color::DarkGray)))),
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

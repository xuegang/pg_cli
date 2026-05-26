use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::{Block, Borders, Paragraph},
    text::{Line, Span},
};
use crate::types::*;
use super::panel_border_style;

pub fn render_sidebar(frame: &mut Frame, area: Rect, sidebar: &SidebarState, is_active: bool) {
    let block = Block::default()
        .title(" Schemas ")
        .borders(Borders::ALL)
        .border_style(panel_border_style(is_active));

    let mut lines: Vec<Line> = Vec::new();

    if sidebar.schemas.is_empty() {
        lines.push(Line::from(Span::styled(
            " No connection or loading...",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for (i, schema) in sidebar.schemas.iter().enumerate() {
            let is_expanded = sidebar.expanded_schemas.contains(&schema.name);
            let selected = sidebar.selected_schema == Some(i) && sidebar.selected_table.is_none();

            let prefix = if is_expanded { "▼ " } else { "▶ " };
            let schema_style = if selected && is_active {
                Style::default().fg(Color::Black).bg(Color::Cyan)
            } else {
                Style::default().fg(Color::Green)
            };

            lines.push(Line::from(Span::styled(
                format!("{}{}", prefix, schema.name),
                schema_style,
            )));

            if is_expanded {
                for (j, table) in schema.tables.iter().enumerate() {
                    let is_selected = sidebar.selected_table == Some((i, j));
                    let table_style = if is_selected && is_active {
                        Style::default().fg(Color::Black).bg(Color::Cyan)
                    } else {
                        Style::default().fg(Color::White)
                    };

                    lines.push(Line::from(Span::styled(
                        format!("  ├─ {}", table),
                        table_style,
                    )));
                }
            }
        }
    }

    if let Some(details) = &sidebar.table_details {
        lines.push(Line::from(""));

        let selected_table_name = sidebar
            .selected_schema
            .and_then(|si| sidebar.schemas.get(si))
            .and_then(|s| {
                sidebar
                    .selected_table
                    .and_then(|(_, ti)| s.tables.get(ti))
            })
            .cloned()
            .unwrap_or_default();

        lines.push(Line::from(Span::styled(
            format!("[ {} ]", selected_table_name),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )));

        for col in details {
            let pk_mark = if col.is_primary_key { " PK" } else { "" };
            let nullable_mark = if col.is_nullable { "" } else { " NN" };
            let extra = format!("{}{}", pk_mark, nullable_mark);

            let col_line = format!(
                " {}  {} {}",
                col.name,
                col.data_type,
                if extra.is_empty() { String::new() } else { format!("[{}]", extra) }
            );
            lines.push(Line::from(Span::styled(col_line, Style::default().fg(Color::White))));
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(block)
        .scroll((sidebar.scroll_offset, 0));

    frame.render_widget(paragraph, area);
}

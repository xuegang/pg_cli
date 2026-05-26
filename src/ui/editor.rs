use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color},
    widgets::{Block, Borders, Paragraph, Clear, Wrap},
    text::{Line, Span},
};
use crate::types::EditorState;
use super::panel_border_style;

const PROMPT: &str = "=# ";
const PROMPT_CONT: &str = "-# ";
const PROMPT_W: usize = 3;

fn render_completion_popup(frame: &mut Frame, area: Rect, editor: &EditorState) {
    if !editor.completion.visible || editor.completion.items.is_empty() {
        return;
    }
    let popup_h = (editor.completion.items.len() as u16).min(6) + 2;
    let popup_w = 22u16.min(area.width);
    let popup_x = area.x + area.width.saturating_sub(popup_w);
    let popup_y = area.y + area.height.saturating_sub(popup_h).saturating_sub(1);

    let popup_area = Rect { x: popup_x, y: popup_y, width: popup_w, height: popup_h };

    let items: Vec<Line> = editor.completion.items
        .iter()
        .enumerate()
        .take(6)
        .map(|(i, kw)| {
            if i == editor.completion.selected {
                Line::from(Span::styled(
                    format!(" {}", kw),
                    Style::default().fg(Color::Black).bg(Color::Cyan),
                ))
            } else {
                Line::from(Span::styled(
                    format!(" {}", kw),
                    Style::default().fg(Color::White),
                ))
            }
        })
        .collect();

    frame.render_widget(Clear, popup_area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" ✦ Complete ");
    let inner = block.inner(popup_area);
    let para = Paragraph::new(items).block(block);
    frame.render_widget(para, inner);
}

fn render_history_popup(frame: &mut Frame, area: Rect, editor: &EditorState) {
    if !editor.history_popup.visible || editor.history_popup.items.is_empty() {
        return;
    }
    let max_items = 8;
    let popup_h = (editor.history_popup.items.len() as u16).min(max_items) + 4; // items + filter + border*2
    let popup_w = 50u16.min(area.width.saturating_sub(2));
    let popup_x = area.x + (area.width.saturating_sub(popup_w)) / 2;
    let popup_y = area.y + area.height.saturating_sub(popup_h).saturating_sub(1);

    let popup_area = Rect { x: popup_x, y: popup_y, width: popup_w, height: popup_h };

    let mut lines: Vec<Line> = Vec::new();
    let filter_display = if editor.history_popup.filter.is_empty() {
        " (type to filter)".to_string()
    } else {
        format!(" filter: {}", editor.history_popup.filter)
    };
    lines.push(Line::from(Span::styled(filter_display, Style::default().fg(Color::Green))));
    lines.push(Line::from(Span::styled("", Style::default())));

    for (i, item) in editor.history_popup.items.iter().take(max_items as usize).enumerate() {
        let display = if item.len() > 44 { format!("{}..", &item[..42]) } else { item.clone() };
        if i == editor.history_popup.selected {
            lines.push(Line::from(Span::styled(
                format!(" ▸ {}", display),
                Style::default().fg(Color::Black).bg(Color::Cyan),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                format!("   {}", display),
                Style::default().fg(Color::White),
            )));
        }
    }

    frame.render_widget(Clear, popup_area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" 📋 History ");
    let para = Paragraph::new(lines).block(block).wrap(Wrap { trim: true });
    frame.render_widget(para, popup_area);
}

pub fn render_editor(frame: &mut Frame, area: Rect, editor: &EditorState, is_active: bool) {
    let block = Block::default()
        .title(format!(
            " SQL Editor {} ",
            if is_active { "" } else { "" }
        ))
        .borders(Borders::ALL)
        .border_style(panel_border_style(is_active));

    let inner = block.inner(area);

    let max_line_num = editor.lines.len();
    let line_num_width = max_line_num.to_string().len().max(3);

    let text: Vec<Line> = editor
        .lines
        .iter()
        .enumerate()
        .skip(editor.scroll_offset as usize)
        .take(inner.height as usize - 1)
        .map(|(i, line)| {
            let line_num = format!("{:>width$}│ ", i + 1, width = line_num_width);
            let prompt = if i == 0 { PROMPT } else { PROMPT_CONT };
            Line::from(vec![
                Span::styled(line_num, Style::default().fg(Color::DarkGray)),
                Span::styled(prompt, Style::default().fg(Color::Green)),
                Span::raw(line),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(text)
        .block(block)
        .scroll((0, 0));

    frame.render_widget(paragraph, area);

    render_completion_popup(frame, area, editor);
    render_history_popup(frame, area, editor);

    if is_active {
        let vis_line = editor.cursor_line as i16 - editor.scroll_offset as i16;
        let max_visible = inner.height.saturating_sub(1);
        if vis_line >= 0 && (vis_line as u16) < max_visible {
            let cx = (inner.x + line_num_width as u16 + 2 + PROMPT_W as u16 + editor.cursor_col as u16)
                .min(inner.x + inner.width.saturating_sub(1));
            let cy = inner.y + vis_line as u16;
            frame.set_cursor_position((cx, cy));
        }
    }
}

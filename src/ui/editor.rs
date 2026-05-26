use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color},
    widgets::{Block, Borders, Paragraph},
    text::{Line, Span},
};
use crate::types::EditorState;
use super::panel_border_style;

pub fn render_editor(frame: &mut Frame, area: Rect, editor: &EditorState, is_active: bool) {
    let block = Block::default()
        .title(" SQL Editor ")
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
            Line::from(vec![
                Span::styled(line_num, Style::default().fg(Color::DarkGray)),
                Span::raw(line),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(text)
        .block(block)
        .scroll((0, 0));

    frame.render_widget(paragraph, area);
}

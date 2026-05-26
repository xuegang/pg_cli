use ratatui::{Frame, layout::Rect, style::{Style, Color}, widgets::{Block, Borders, Paragraph}};
use crate::types::*;
pub fn render_editor(frame: &mut Frame, area: Rect, state: &EditorState, is_active: bool) {
    let block = Block::default().title(" SQL Editor ").borders(Borders::ALL);
    frame.render_widget(Paragraph::new("").block(block), area);
}

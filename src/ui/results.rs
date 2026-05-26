use ratatui::{Frame, layout::Rect, style::{Style, Color}, widgets::{Block, Borders, Paragraph}};
use crate::types::*;
pub fn render_results(frame: &mut Frame, area: Rect, state: &ResultsState, is_active: bool) {
    let block = Block::default().title(" Results ").borders(Borders::ALL);
    frame.render_widget(Paragraph::new("").block(block), area);
}

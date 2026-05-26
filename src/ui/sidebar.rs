use ratatui::{Frame, layout::Rect, style::{Style, Color}, widgets::{Block, Borders, Paragraph}};
use crate::types::*;
pub fn render_sidebar(frame: &mut Frame, area: Rect, state: &SidebarState, is_active: bool) {
    let block = Block::default().title(" Schemas ").borders(Borders::ALL);
    frame.render_widget(Paragraph::new("").block(block), area);
}

use ratatui::{Frame, layout::Rect, style::{Style, Color}, widgets::Paragraph, text::Span};
use crate::types::*;
pub fn render_status(frame: &mut Frame, area: Rect, state: &StatusState) {
    frame.render_widget(Paragraph::new(""), area);
}

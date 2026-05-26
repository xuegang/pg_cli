use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color},
    widgets::Paragraph,
    text::{Line, Span},
};
use crate::types::StatusState;

pub fn render_status(frame: &mut Frame, area: Rect, status: &StatusState) {
    let (icon, icon_color) = if status.connected {
        ("(o)", Color::Green)
    } else if status.error_message.is_some() {
        ("(x)", Color::Red)
    } else {
        ("(o)", Color::DarkGray)
    };

    let status_text = if let Some(err) = &status.error_message {
        format!("{} {}", icon, err)
    } else if status.connected {
        format!("{} {}:{} | {}", icon, status.host, status.port, status.db_name)
    } else {
        format!("{} Disconnected", icon)
    };

    let left = Span::styled(&status_text, Style::default().fg(icon_color));
    let right = Span::styled(
        &status.version,
        Style::default().fg(Color::DarkGray),
    );

    let line = Line::from(vec![left, Span::raw(" "), right]);

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(Color::Rgb(20, 20, 30))),
        area,
    );
}

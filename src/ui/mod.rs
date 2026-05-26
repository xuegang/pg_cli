use ratatui::{
    Frame,
    layout::{Layout, Direction, Constraint},
    style::{Style, Color},
};
use crate::types::*;

mod sidebar;
mod editor;
mod results;
mod status;

pub use sidebar::render_sidebar;
pub use editor::render_editor;
pub use results::render_results;
pub use status::render_status;

pub fn panel_border_style(is_active: bool) -> Style {
    if is_active {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    }
}

pub fn render(frame: &mut Frame, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(frame.area());

    render_status(frame, chunks[1], &state.status);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(chunks[0]);

    render_sidebar(frame, main_chunks[0], &state.sidebar, state.active_panel == Panel::Sidebar);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    render_editor(frame, right_chunks[0], &state.editor, state.active_panel == Panel::Editor);
    render_results(frame, right_chunks[1], &state.results, state.active_panel == Panel::Results);
}

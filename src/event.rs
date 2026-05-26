use crossterm::event::{KeyCode, KeyModifiers, KeyEvent};
use crate::types::*;

pub enum Action {
    Quit,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Enter,
    ExpandCollapse,
    ExecuteSql,
    SwitchTabLeft,
    SwitchTabRight,
    TabNext,
    TabPrev,
    InsertChar(char),
    DeleteChar,
    BackspaceChar,
    Newline,
    None,
}

pub fn handle_key_event(app: &mut AppState, key: KeyEvent) -> Action {
    match app.active_panel {
        Panel::Sidebar => handle_sidebar_key(app, key),
        Panel::Editor => handle_editor_key(app, key),
        Panel::Results => handle_results_key(app, key),
    }
}

fn handle_sidebar_key(_app: &mut AppState, key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Up => Action::MoveUp,
        KeyCode::Down => Action::MoveDown,
        KeyCode::Right | KeyCode::Enter => Action::Enter,
        KeyCode::Left => Action::ExpandCollapse,
        KeyCode::Tab => Action::TabNext,
        KeyCode::BackTab => Action::TabPrev,
        KeyCode::Char('q') => Action::Quit,
        _ => Action::None,
    }
}

fn handle_editor_key(_app: &mut AppState, key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
        KeyCode::Enter => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                Action::ExecuteSql
            } else {
                Action::Newline
            }
        }
        KeyCode::Tab => Action::TabNext,
        KeyCode::BackTab => Action::TabPrev,
        KeyCode::Up => Action::MoveUp,
        KeyCode::Down => Action::MoveDown,
        KeyCode::Left => Action::MoveLeft,
        KeyCode::Right => Action::MoveRight,
        KeyCode::Backspace => Action::BackspaceChar,
        KeyCode::Delete => Action::DeleteChar,
        KeyCode::Char(c) => Action::InsertChar(c),
        _ => Action::None,
    }
}

fn handle_results_key(_app: &mut AppState, key: KeyEvent) -> Action {
    match (key.code, key.modifiers) {
        (KeyCode::Char('c'), mods) if mods.contains(KeyModifiers::CONTROL) => Action::Quit,
        (KeyCode::Up, _) => Action::MoveUp,
        (KeyCode::Down, _) => Action::MoveDown,
        (KeyCode::Left, mods) if mods.contains(KeyModifiers::CONTROL) => Action::SwitchTabLeft,
        (KeyCode::Right, mods) if mods.contains(KeyModifiers::CONTROL) => Action::SwitchTabRight,
        (KeyCode::Left, _) => Action::MoveLeft,
        (KeyCode::Right, _) => Action::MoveRight,
        (KeyCode::Tab, _) => Action::TabNext,
        (KeyCode::BackTab, _) => Action::TabPrev,
        (KeyCode::Char('q'), _) => Action::Quit,
        _ => Action::None,
    }
}

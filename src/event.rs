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
    CloseTab,
    HistoryPrev,
    HistoryNext,
    PopupPrev,
    PopupNext,
    PopupAccept,
    PopupDismiss,
    ToggleHistory,
    None,
}

pub fn handle_key_event(app: &mut AppState, key: KeyEvent) -> Action {
    // Ctrl+W 全局关闭标签
    if key.code == KeyCode::Char('w') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return Action::CloseTab;
    }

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

fn handle_editor_key(app: &mut AppState, key: KeyEvent) -> Action {
    // 优先处理弹窗
    if app.editor.history_popup.visible {
        return match key.code {
            KeyCode::Up | KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PopupPrev,
            KeyCode::Down | KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::PopupNext,
            KeyCode::Enter => Action::PopupAccept,
            KeyCode::Esc => Action::PopupDismiss,
            KeyCode::Char(c) if !c.is_control() => Action::InsertChar(c),
            _ => Action::None,
        };
    }
    if app.editor.completion.visible {
        match key.code {
            KeyCode::Up => return Action::PopupPrev,
            KeyCode::Down => return Action::PopupNext,
            KeyCode::Enter | KeyCode::Tab => return Action::PopupAccept,
            KeyCode::Esc => return Action::PopupDismiss,
            _ => {},
        }
    }

    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
        KeyCode::F(5) => Action::ExecuteSql,
        KeyCode::F(8) => Action::ToggleHistory,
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
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::HistoryPrev,
        KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::HistoryNext,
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

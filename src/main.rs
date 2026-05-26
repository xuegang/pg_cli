mod app;
mod cli;
mod db;
mod event;
mod types;
mod ui;

const SQL_KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "IN", "IS", "NULL",
    "AS", "ON", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "CROSS", "FULL",
    "UNION", "ALL", "DISTINCT", "ORDER", "BY", "ASC", "DESC",
    "GROUP", "HAVING", "LIMIT", "OFFSET", "TOP",
    "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
    "CREATE", "TABLE", "ALTER", "DROP", "INDEX", "VIEW",
    "IF", "EXISTS", "PRIMARY", "KEY", "FOREIGN", "REFERENCES",
    "CONSTRAINT", "DEFAULT", "CHECK", "UNIQUE", "CASCADE",
    "BEGIN", "COMMIT", "ROLLBACK", "WITH", "RECURSIVE",
    "CASE", "WHEN", "THEN", "ELSE", "END",
    "CAST", "COALESCE", "NULLIF",
    "TRUE", "FALSE", "BETWEEN", "LIKE", "ILIKE",
    "COUNT", "SUM", "AVG", "MIN", "MAX",
    "EXISTS", "ANY", "SOME", "INTERSECT", "EXCEPT",
    "FETCH", "NEXT", "ROWS", "ONLY",
    "OVER", "PARTITION", "ROW_NUMBER", "RANK", "DENSE_RANK",
    "LAG", "LEAD", "FIRST_VALUE", "LAST_VALUE",
    "EXPLAIN", "ANALYZE", "VACUUM", "ANALYSE",
    "SERIAL", "BIGSERIAL", "SMALLSERIAL",
    "INTEGER", "BIGINT", "SMALLINT", "NUMERIC", "DECIMAL",
    "CHARACTER", "VARYING", "TEXT", "BOOLEAN", "DATE", "TIMESTAMP", "TIME",
    "ZONE", "INTERVAL", "UUID", "JSON", "JSONB", "BYTEA",
    "ARRAY", "ENUM", "TYPE", "DOMAIN",
    "CURRENT_DATE", "CURRENT_TIME", "CURRENT_TIMESTAMP", "NOW",
    "ROW", "TYPE", "LANGUAGE", "RETURNS", "CALLED", "STABLE", "VOLATILE",
    "SECURITY", "INVOKER", "DEFINER",
    "GRANT", "REVOKE", "ROLE", "USER", "PUBLIC",
    "TRUNCATE", "REINDEX", "CLUSTER",
    "EXECUTE", "FUNCTION", "PROCEDURE", "TRIGGER",
];

use clap::Parser;
use crossterm::{
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
    execute,
    event::{self as crossterm_event, Event, KeyEventKind},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use app::App;
use cli::Cli;
use event::Action;
use types::*;

#[tokio::main]
async fn main() -> io::Result<()> {
    let cli = Cli::parse();
    let config = cli.to_connection_config();

    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(&config);
    app.connect(&config).await;

    if app.has_db() {
        match db::load_schemas(app.client()).await {
            Ok(schemas) => {
                app.state.sidebar.schemas = schemas
                    .into_iter()
                    .map(|name| SchemaNode {
                        name,
                        tables: Vec::new(),
                    })
                    .collect();
            }
            Err(e) => {
                app.state.status.error_message = Some(e);
            }
        }
    }

    let res = run_app(&mut terminal, &mut app).await;

    terminal::disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn get_current_word(editor: &EditorState) -> String {
    if editor.lines.is_empty() || editor.cursor_line >= editor.lines.len() {
        return String::new();
    }
    let line = &editor.lines[editor.cursor_line];
    let col = editor.cursor_col.min(line.len());
    if col == 0 {
        return String::new();
    }
    let before = &line[..col];
    let word_start = before.rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|i| i + 1).unwrap_or(0);
    before[word_start..].to_string()
}

fn update_completion(editor: &mut EditorState) {
    if editor.history_popup.visible {
        return;
    }
    let word = get_current_word(editor);
    if word.len() >= 1 {
        let upper = word.to_uppercase();
        let matches: Vec<String> = SQL_KEYWORDS.iter()
            .filter(|kw| kw.starts_with(&upper))
            .map(|s| s.to_string())
            .collect();
        if !matches.is_empty() {
            editor.completion.visible = true;
            editor.completion.items = matches;
            editor.completion.selected = 0;
            return;
        }
    }
    editor.completion.visible = false;
    editor.completion.items.clear();
}

async fn run_app<B: ratatui::backend::Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, &app.state))?;

        if crossterm_event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = crossterm_event::read()? {
                if key.kind == KeyEventKind::Press {
                    let action = event::handle_key_event(&mut app.state, key);
                    apply_action(app, action).await;
                }
            }
        }

        if app.state.should_quit {
            break;
        }
    }

    Ok(())
}

async fn apply_action(app: &mut App, action: Action) {
    match action {
        Action::Quit => {
            app.state.should_quit = true;
        }

        Action::TabNext => {
            app.state.active_panel = match app.state.active_panel {
                Panel::Sidebar => Panel::Editor,
                Panel::Editor => Panel::Results,
                Panel::Results => Panel::Sidebar,
            };
        }
        Action::TabPrev => {
            app.state.active_panel = match app.state.active_panel {
                Panel::Sidebar => Panel::Results,
                Panel::Editor => Panel::Sidebar,
                Panel::Results => Panel::Editor,
            };
        }

        Action::MoveUp => {
            match app.state.active_panel {
                Panel::Sidebar => {
                    let sidebar = &mut app.state.sidebar;
                    if let Some((si, ti)) = sidebar.selected_table {
                        if ti > 0 {
                            sidebar.selected_table = Some((si, ti - 1));
                            load_table_details(app, si, ti - 1).await;
                        } else {
                            sidebar.selected_table = None;
                        }
                    } else if let Some(si) = sidebar.selected_schema {
                        if si > 0 {
                            sidebar.selected_schema = Some(si - 1);
                        }
                    }
                }
                Panel::Editor => {
                    let editor = &mut app.state.editor;
                    if editor.cursor_line > 0 {
                        editor.cursor_line -= 1;
                        if editor.cursor_line < editor.scroll_offset as usize {
                            editor.scroll_offset = editor.scroll_offset.saturating_sub(1);
                        }
                    }
                }
                Panel::Results => {
                    if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                        if tab.scroll_y > 0 {
                            tab.scroll_y -= 1;
                        }
                    }
                }
            }
        }
        Action::MoveDown => {
            match app.state.active_panel {
                Panel::Sidebar => {
                    let sidebar = &mut app.state.sidebar;
                    if let Some((si, ti)) = sidebar.selected_table {
                        if let Some(schema) = sidebar.schemas.get(si) {
                            if ti + 1 < schema.tables.len() {
                                sidebar.selected_table = Some((si, ti + 1));
                                load_table_details(app, si, ti + 1).await;
                            }
                        }
                    } else if let Some(si) = sidebar.selected_schema {
                        if si + 1 < sidebar.schemas.len() {
                            sidebar.selected_schema = Some(si + 1);
                        }
                    } else if !sidebar.schemas.is_empty() {
                        sidebar.selected_schema = Some(0);
                    }
                }
                Panel::Editor => {
                    let editor = &mut app.state.editor;
                    if editor.cursor_line + 1 < editor.lines.len() {
                        editor.cursor_line += 1;
                        if editor.cursor_line >= editor.scroll_offset as usize + 10 {
                            editor.scroll_offset = editor.scroll_offset.saturating_add(1);
                        }
                    }
                }
                Panel::Results => {
                    if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                        if (tab.scroll_y as usize) + 1 < tab.rows.len() {
                            tab.scroll_y += 1;
                        }
                    }
                }
            }
        }
        Action::MoveLeft => {
            match app.state.active_panel {
                Panel::Editor => {
                    let editor = &mut app.state.editor;
                    if editor.cursor_col > 0 {
                        editor.cursor_col -= 1;
                    } else if editor.cursor_line > 0 {
                        editor.cursor_line -= 1;
                        editor.cursor_col = editor.lines[editor.cursor_line].len();
                    }
                }
                Panel::Results => {
                    if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                        tab.scroll_x = tab.scroll_x.saturating_sub(1);
                    }
                }
                _ => {}
            }
        }
        Action::MoveRight => {
            match app.state.active_panel {
                Panel::Editor => {
                    let editor = &mut app.state.editor;
                    let current_line_len = editor.lines[editor.cursor_line].len();
                    if editor.cursor_col < current_line_len {
                        editor.cursor_col += 1;
                    } else if editor.cursor_line + 1 < editor.lines.len() {
                        editor.cursor_line += 1;
                        editor.cursor_col = 0;
                    }
                }
                Panel::Results => {
                    if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                        tab.scroll_x += 1;
                    }
                }
                _ => {}
            }
        }

        Action::Enter => {
            if app.state.active_panel == Panel::Sidebar {
                let sidebar = &mut app.state.sidebar;
                if let Some(si) = sidebar.selected_schema {
                    let schema_name = sidebar.schemas[si].name.clone();
                    if sidebar.expanded_schemas.contains(&schema_name) {
                        if sidebar.selected_table.is_none() {
                            if !sidebar.schemas[si].tables.is_empty() {
                                sidebar.selected_table = Some((si, 0));
                                load_table_details(app, si, 0).await;
                            }
                        }
                    } else {
                        if let Some(client) = &app.db_client {
                            let tables = db::load_tables(client, &schema_name).await.unwrap_or_default();
                            sidebar.schemas[si].tables = tables;
                            sidebar.expanded_schemas.insert(schema_name);
                        }
                    }
                }
            }
        }
        Action::ExpandCollapse => {
            if app.state.active_panel == Panel::Sidebar {
                let sidebar = &mut app.state.sidebar;
                if let Some((_si, _)) = sidebar.selected_table {
                    sidebar.selected_table = None;
                } else if let Some(si) = sidebar.selected_schema {
                    let name = sidebar.schemas[si].name.clone();
                    if sidebar.expanded_schemas.contains(&name) {
                        sidebar.expanded_schemas.remove(&name);
                    }
                }
            }
        }

        Action::InsertChar(c) => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                if editor.history_popup.visible {
                    editor.history_popup.filter.push(c);
                    let filter = editor.history_popup.filter.to_uppercase();
                    editor.history_popup.items = editor.history.iter()
                        .rev()
                        .filter(|s| s.to_uppercase().contains(&filter))
                        .cloned()
                        .collect();
                    editor.history_popup.selected = 0;
                    return;
                }
                let line = &mut editor.lines[editor.cursor_line];
                line.insert(editor.cursor_col, c);
                editor.cursor_col += 1;
                update_completion(editor);
            }
        }
        Action::BackspaceChar => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                if editor.history_popup.visible {
                    editor.history_popup.filter.pop();
                    let filter = editor.history_popup.filter.to_uppercase();
                    if filter.is_empty() {
                        editor.history_popup.items = editor.history.iter().rev().cloned().collect();
                    } else {
                        editor.history_popup.items = editor.history.iter()
                            .rev()
                            .filter(|s| s.to_uppercase().contains(&filter))
                            .cloned()
                            .collect();
                    }
                    editor.history_popup.selected = 0;
                    return;
                }
                if editor.cursor_col > 0 {
                    let line = &mut editor.lines[editor.cursor_line];
                    line.remove(editor.cursor_col - 1);
                    editor.cursor_col -= 1;
                } else if editor.cursor_line > 0 {
                    let prev_line_len = editor.lines[editor.cursor_line - 1].len();
                    let current_line = editor.lines.remove(editor.cursor_line);
                    editor.lines[editor.cursor_line - 1].push_str(&current_line);
                    editor.cursor_line -= 1;
                    editor.cursor_col = prev_line_len;
                }
                update_completion(editor);
            }
        }
        Action::DeleteChar => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                let current_line_len = editor.lines[editor.cursor_line].len();
                if editor.cursor_col < current_line_len {
                    let line = &mut editor.lines[editor.cursor_line];
                    line.remove(editor.cursor_col);
                } else if editor.cursor_line + 1 < editor.lines.len() {
                    let next_line = editor.lines.remove(editor.cursor_line + 1);
                    editor.lines[editor.cursor_line].push_str(&next_line);
                }
                update_completion(editor);
            }
        }
        Action::Newline => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                let current_line = &editor.lines[editor.cursor_line];
                let new_line = current_line[editor.cursor_col..].to_string();
                editor.lines[editor.cursor_line] = current_line[..editor.cursor_col].to_string();
                editor.cursor_line += 1;
                editor.cursor_col = 0;
                editor.lines.insert(editor.cursor_line, new_line);
            }
        }

                        Action::ExecuteSql => {
            if app.state.active_panel == Panel::Editor {
                if let Some(client) = &app.db_client {
                    let sql = app.state.editor.lines.join("\n");
                    if !sql.trim().is_empty() {
                        let trimmed = sql.trim().to_string();
                        if app.state.editor.history.last() != Some(&trimmed) {
                            app.state.editor.history.push(trimmed);
                        }
                        app.state.editor.history_idx = None;
                        app.state.editor.history_saved.clear();
                        match db::execute_query(client, &sql).await {
                            Ok((columns, rows, status_msg)) => {
                                let tab_title = format!("Q{}", app.state.results.tabs.len() + 1);
                                let tab = ResultTab::new(tab_title, columns, rows, status_msg);
                                app.state.results.tabs.push(tab);
                                app.state.results.active_tab = app.state.results.tabs.len() - 1;
                            }
                            Err(e) => {
                                let error_tab = ResultTab::new(
                                    "Error".to_string(),
                                    vec![],
                                    vec![],
                                    e,
                                );
                                app.state.results.tabs.push(error_tab);
                                app.state.results.active_tab = app.state.results.tabs.len() - 1;
                            }
                        }
                    }
                }
            }
        }

        Action::SwitchTabLeft => {
            if app.state.results.active_tab > 0 {
                app.state.results.active_tab -= 1;
            }
        }
        Action::SwitchTabRight => {
            if app.state.results.active_tab + 1 < app.state.results.tabs.len() {
                app.state.results.active_tab += 1;
            }
        }

        Action::CloseTab => {
            if !app.state.results.tabs.is_empty() {
                let idx = app.state.results.active_tab;
                app.state.results.tabs.remove(idx);
                if !app.state.results.tabs.is_empty() {
                    app.state.results.active_tab = app.state.results.active_tab.min(app.state.results.tabs.len() - 1);
                }
            }
        }

        Action::PopupPrev => {
            if app.state.editor.history_popup.visible {
                let p = &mut app.state.editor.history_popup;
                if p.selected > 0 { p.selected -= 1; }
            } else if app.state.editor.completion.visible {
                let c = &mut app.state.editor.completion;
                if c.selected > 0 { c.selected -= 1; }
            }
        }
        Action::PopupNext => {
            if app.state.editor.history_popup.visible {
                let p = &mut app.state.editor.history_popup;
                if p.selected + 1 < p.items.len() { p.selected += 1; }
            } else if app.state.editor.completion.visible {
                let c = &mut app.state.editor.completion;
                if c.selected + 1 < c.items.len() { c.selected += 1; }
            }
        }
        Action::PopupAccept => {
            if app.state.editor.history_popup.visible {
                let item = {
                    let p = &app.state.editor.history_popup;
                    p.items.get(p.selected).cloned()
                };
                if let Some(item) = item {
                    app.state.editor.lines = item.split('\n').map(String::from).collect();
                    if app.state.editor.lines.is_empty() {
                        app.state.editor.lines = vec![String::new()];
                    }
                    app.state.editor.cursor_line = app.state.editor.lines.len() - 1;
                    app.state.editor.cursor_col = app.state.editor.lines[app.state.editor.cursor_line].len();
                    app.state.editor.scroll_offset = 0;
                }
                app.state.editor.history_popup.visible = false;
            } else if app.state.editor.completion.visible {
                let kw = {
                    let c = &app.state.editor.completion;
                    c.items.get(c.selected).cloned()
                };
                if let Some(kw) = kw {
                    let editor = &mut app.state.editor;
                    let line = editor.cursor_line;
                    let col = editor.cursor_col;
                    let content = editor.lines[line].clone();
                    let before = &content[..col.min(content.len())];
                    let word_start = before.rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|i| i + 1).unwrap_or(0);
                    let suffix = &content[col..];
                    editor.lines[line] = format!("{}{}{}", &content[..word_start], &kw, suffix);
                    editor.cursor_col = word_start + kw.len();
                }
                app.state.editor.completion.visible = false;
                app.state.editor.completion.items.clear();
            }
        }
        Action::PopupDismiss => {
            app.state.editor.history_popup.visible = false;
            app.state.editor.history_popup.filter.clear();
            app.state.editor.completion.visible = false;
            app.state.editor.completion.items.clear();
        }
        Action::ToggleHistory => {
            if app.state.active_panel == Panel::Editor {
                let popup = &mut app.state.editor.history_popup;
                popup.visible = !popup.visible;
                if popup.visible {
                    popup.items = app.state.editor.history.clone();
                    popup.items.reverse();
                    popup.selected = 0;
                }
            }
        }

        Action::HistoryPrev => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                if editor.history.is_empty() {
                    return;
                }
                if editor.history_idx.is_none() {
                    editor.history_saved = editor.lines.join("\n");
                    editor.history_idx = Some(editor.history.len() - 1);
                } else if editor.history_idx.unwrap() > 0 {
                    editor.history_idx = Some(editor.history_idx.unwrap() - 1);
                }
                let idx = editor.history_idx.unwrap();
                editor.lines = editor.history[idx].split('\n').map(String::from).collect();
                if editor.lines.is_empty() {
                    editor.lines = vec![String::new()];
                }
                editor.cursor_line = editor.lines.len() - 1;
                editor.cursor_col = editor.lines[editor.cursor_line].len();
                editor.scroll_offset = 0;
            }
        }
        Action::HistoryNext => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
                if let Some(idx) = editor.history_idx {
                    if idx + 1 < editor.history.len() {
                        editor.history_idx = Some(idx + 1);
                        editor.lines = editor.history[idx + 1].split('\n').map(String::from).collect();
                    } else {
                        // 回到编辑的內容
                        editor.history_idx = None;
                        let saved = std::mem::take(&mut editor.history_saved);
                        editor.lines = if saved.is_empty() {
                            vec![String::new()]
                        } else {
                            saved.split('\n').map(String::from).collect()
                        };
                    }
                    if editor.lines.is_empty() {
                        editor.lines = vec![String::new()];
                    }
                    editor.cursor_line = editor.lines.len() - 1;
                    editor.cursor_col = editor.lines[editor.cursor_line].len();
                    editor.scroll_offset = 0;
                }
            }
        }

        Action::None => {}
    }
}

async fn load_table_details(app: &mut App, schema_idx: usize, table_idx: usize) {
    if let Some(client) = &app.db_client {
        if let Some(schema) = app.state.sidebar.schemas.get(schema_idx) {
            if let Some(table_name) = schema.tables.get(table_idx) {
                match db::load_table_columns(client, &schema.name, table_name).await {
                    Ok(columns) => {
                        app.state.sidebar.table_details = Some(columns.clone());

                        let col_defs: Vec<ColumnDef> = columns.iter().map(|c| ColumnDef {
                            name: c.name.clone(),
                        }).collect();
                        let rows: Vec<Vec<String>> = columns.iter().map(|c| vec![
                            c.name.clone(),
                            c.data_type.clone(),
                            if c.is_nullable { "YES".to_string() } else { "NO".to_string() },
                            if c.is_primary_key { "PK".to_string() } else { String::new() },
                            c.default_value.clone().unwrap_or_default(),
                        ]).collect();

                        let tab_title = format!("T:{}", table_name);
                        let tab = ResultTab::new(tab_title, col_defs, rows, String::new());
                        app.state.results.tabs.push(tab);
                        app.state.results.active_tab = app.state.results.tabs.len() - 1;
                    }
                    Err(e) => {
                        app.state.status.error_message = Some(e);
                    }
                }
            }
        }
    }
}

mod app;
mod cli;
mod db;
mod event;
mod types;
mod ui;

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
                let line = &mut editor.lines[editor.cursor_line];
                line.insert(editor.cursor_col, c);
                editor.cursor_col += 1;
            }
        }
        Action::BackspaceChar => {
            if app.state.active_panel == Panel::Editor {
                let editor = &mut app.state.editor;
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
                        match db::execute_query(client, &sql).await {
                            Ok((columns, rows, status_msg)) => {
                                let tab_title = format!("Q{}", app.state.results.tabs.len() + 1);
                                let tab = ResultTab::new(tab_title, columns, rows, status_msg);
                                app.state.results.tabs.push(tab);
                                app.state.results.active_tab = app.state.results.tabs.len() - 1;
                                app.state.active_panel = Panel::Results;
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

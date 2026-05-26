# pg_cli Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a PostgreSQL TUI client with schema browser, SQL editor, and scrollable result table.

**Architecture:** Single-threaded async event loop using ratatui for rendering and crossterm for input. tokio-postgres for async DB queries. clap for CLI argument parsing. All state lives in AppState struct, rendered by per-component render functions.

**Tech Stack:** Rust, ratatui 0.28, crossterm 0.28, tokio-postgres 0.7, clap 4.x, tokio 1.x

---

## File Structure

```
pg_cli/
├── Cargo.toml
└── src/
    ├── main.rs           # 入口: 参数解析、连接 DB、启动事件循环
    ├── app.rs            # AppState 定义、初始化、update/渲染入口
    ├── db.rs             # tokio-postgres 连接管理 + 查询执行
    ├── cli.rs            # clap 命令行参数解析
    ├── event.rs          # 键盘事件处理分发
    ├── types.rs          # 公共类型定义
    └── ui/
        ├── mod.rs        # render 分发
        ├── sidebar.rs    # 侧边栏渲染
        ├── editor.rs     # SQL 编辑器渲染
        ├── results.rs    # 结果表格 + 标签渲染
        └── status.rs     # 状态栏渲染
```

---

### Task 1: Project scaffold

**Files:**
- Create: `Cargo.toml`

- [ ] **Step 1: Create Cargo.toml**

```toml
[package]
name = "pg_cli"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "0.28"
crossterm = "0.28"
tokio = { version = "1", features = ["full"] }
tokio-postgres = "0.7"
clap = { version = "4", features = ["derive"] }

[profile.release]
opt-level = 2
```

- [ ] **Step 2: Create src/main.rs as placeholder**

```rust
fn main() {
    println!("pg_cli placeholder");
}
```

- [ ] **Step 3: Verify build**

Run: `cargo check`
Expected: Build succeeds

- [ ] **Step 4: Initialize git repo if not already**

Run: `git init && git add -A && git commit -m "chore: initial scaffold"`
Expected: Clean commit

---

### Task 2: Core types

**Files:**
- Create: `src/types.rs`

- [ ] **Step 1: Write types.rs**

```rust
use tokio_postgres::Row;
use std::collections::HashSet;
use tokio_postgres::Client as PgClient;

/// Which panel currently has keyboard focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Sidebar,
    Editor,
    Results,
}

/// Connection parameters from CLI
#[derive(Debug, Clone)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: Option<String>,
    pub dbname: String,
}

// ── Sidebar types ──

#[derive(Debug, Clone)]
pub struct SchemaNode {
    pub name: String,
    pub tables: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub is_nullable: bool,
    pub is_primary_key: bool,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SidebarState {
    pub schemas: Vec<SchemaNode>,
    pub expanded_schemas: HashSet<String>,
    pub selected_schema: Option<usize>,
    pub selected_table: Option<(usize, usize)>,
    pub table_details: Option<Vec<ColumnInfo>>,
    pub scroll_offset: u16,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            schemas: Vec::new(),
            expanded_schemas: HashSet::new(),
            selected_schema: None,
            selected_table: None,
            table_details: None,
            scroll_offset: 0,
        }
    }
}

// ── Editor types ──

#[derive(Debug, Clone)]
pub struct EditorState {
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub scroll_offset: u16,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_line: 0,
            cursor_col: 0,
            scroll_offset: 0,
        }
    }
}

// ── Results types ──

#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ResultTab {
    pub title: String,
    pub columns: Vec<ColumnDef>,
    pub rows: Vec<Vec<String>>,
    pub scroll_x: u16,
    pub scroll_y: u16,
    pub status_msg: String,
}

impl ResultTab {
    pub fn new(title: String, columns: Vec<ColumnDef>, rows: Vec<Vec<String>>, status_msg: String) -> Self {
        Self {
            title,
            columns,
            rows,
            scroll_x: 0,
            scroll_y: 0,
            status_msg,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResultsState {
    pub tabs: Vec<ResultTab>,
    pub active_tab: usize,
}

impl Default for ResultsState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: 0,
        }
    }
}

// ── Status types ──

#[derive(Debug, Clone)]
pub struct StatusState {
    pub connected: bool,
    pub host: String,
    pub port: u16,
    pub db_name: String,
    pub version: String,
    pub error_message: Option<String>,
}

impl Default for StatusState {
    fn default() -> Self {
        Self {
            connected: false,
            host: String::new(),
            port: 5432,
            db_name: String::new(),
            version: String::new(),
            error_message: None,
        }
    }
}

// ── AppState ──

#[derive(Debug, Clone)]
pub struct AppState {
    pub active_panel: Panel,
    pub sidebar: SidebarState,
    pub editor: EditorState,
    pub results: ResultsState,
    pub status: StatusState,
    pub should_quit: bool,
}
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 3: CLI argument parsing

**Files:**
- Create: `src/cli.rs`

- [ ] **Step 1: Write cli.rs**

```rust
use clap::Parser;
use crate::types::ConnectionConfig;

/// PostgreSQL TUI Client - a modern replacement for psql
#[derive(Parser, Debug)]
#[command(name = "pg_cli", version, about)]
pub struct Cli {
    /// Connection URI (e.g. postgresql://user:pass@host:5432/dbname)
    pub uri: Option<String>,

    /// Database host
    #[arg(short = 'h', long, default_value = "localhost")]
    pub host: String,

    /// Database port
    #[arg(short = 'p', long, default_value_t = 5432)]
    pub port: u16,

    /// Database user
    #[arg(short = 'U', long)]
    pub user: Option<String>,

    /// Database name
    #[arg(short = 'd', long)]
    pub dbname: Option<String>,

    /// Password (will prompt if not provided)
    #[arg(short = 'W', long)]
    pub password: Option<String>,
}

impl Cli {
    pub fn to_connection_config(&self) -> ConnectionConfig {
        // If URI is provided, parse it
        if let Some(uri) = &self.uri {
            let parsed = url::Url::parse(uri).expect("Invalid connection URI");
            let host = parsed.host_str().unwrap_or("localhost").to_string();
            let port = parsed.port().unwrap_or(5432);
            let user = parsed.username().to_string();
            let password = parsed.password().map(|s| s.to_string());
            let dbname = parsed.path().trim_start_matches('/').to_string();

            return ConnectionConfig {
                host: if host.is_empty() { "localhost".to_string() } else { host },
                port,
                user: if user.is_empty() { whoami::username() } else { user },
                password,
                dbname: if dbname.is_empty() { whoami::username() } else { dbname },
            };
        }

        ConnectionConfig {
            host: self.host.clone(),
            port: self.port,
            user: self.user.clone().unwrap_or_else(whoami::username),
            password: self.password.clone(),
            dbname: self.dbname.clone().unwrap_or_else(whoami::username),
        }
    }
}
```

- [ ] **Step 2: Add url and whoami dependencies to Cargo.toml**

Edit `Cargo.toml`:
```toml
[dependencies]
ratatui = "0.28"
crossterm = "0.28"
tokio = { version = "1", features = ["full"] }
tokio-postgres = "0.7"
clap = { version = "4", features = ["derive"] }
url = "2"
whoami = "1"
```

- [ ] **Step 3: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 4: Database module

**Files:**
- Create: `src/db.rs`

- [ ] **Step 1: Write db.rs**

```rust
use tokio_postgres::{Client, NoTls, Row, Error};
use crate::types::{ConnectionConfig, SchemaNode, ColumnInfo, ColumnDef};

pub async fn connect(config: &ConnectionConfig) -> Result<(Client, String), String> {
    let conn_str = format!(
        "host={} port={} user={} dbname={}{}",
        config.host,
        config.port,
        config.user,
        config.dbname,
        config.password.as_ref().map(|p| format!(" password={}", p)).unwrap_or_default(),
    );

    let (client, connection) = tokio_postgres::connect(&conn_str, NoTls)
        .await
        .map_err(|e| format!("Connection failed: {}", e))?;

    // Spawn connection handler in background
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Get server version
    let version_row = client.query_one("SELECT version()", &[]).await
        .map_err(|e| format!("Failed to get version: {}", e))?;
    let version: String = version_row.get(0);
    // Extract short version like "PostgreSQL 16.4"
    let short_version = version.split(',').next().unwrap_or(&version).to_string();

    Ok((client, short_version))
}

pub async fn load_schemas(client: &Client) -> Result<Vec<String>, String> {
    let rows = client
        .query(
            "SELECT schema_name FROM information_schema.schemata ORDER BY schema_name",
            &[],
        )
        .await
        .map_err(|e| format!("Failed to load schemas: {}", e))?;

    Ok(rows.iter().map(|r| r.get::<_, String>(0)).collect())
}

pub async fn load_tables(client: &Client, schema: &str) -> Result<Vec<String>, String> {
    let rows = client
        .query(
            "SELECT table_name FROM information_schema.tables WHERE table_schema = $1 ORDER BY table_name",
            &[&schema],
        )
        .await
        .map_err(|e| format!("Failed to load tables: {}", e))?;

    Ok(rows.iter().map(|r| r.get::<_, String>(0)).collect())
}

pub async fn load_table_columns(client: &Client, schema: &str, table: &str) -> Result<Vec<ColumnInfo>, String> {
    let rows = client
        .query(
            r#"
            SELECT
                c.column_name,
                c.data_type,
                c.is_nullable,
                c.column_default,
                CASE WHEN pk.column_name IS NOT NULL THEN true ELSE false END AS is_pk
            FROM information_schema.columns c
            LEFT JOIN (
                SELECT ku.column_name, ku.table_schema, ku.table_name
                FROM information_schema.table_constraints tc
                JOIN information_schema.key_column_usage ku
                    ON tc.constraint_name = ku.constraint_name
                    AND tc.table_schema = ku.table_schema
                WHERE tc.constraint_type = 'PRIMARY KEY'
            ) pk ON pk.column_name = c.column_name
                AND pk.table_schema = c.table_schema
                AND pk.table_name = c.table_name
            WHERE c.table_schema = $1 AND c.table_name = $2
            ORDER BY c.ordinal_position
            "#,
            &[&schema, &table],
        )
        .await
        .map_err(|e| format!("Failed to load columns: {}", e))?;

    Ok(rows
        .iter()
        .map(|r| ColumnInfo {
            name: r.get(0),
            data_type: r.get(1),
            is_nullable: match r.get::<_, String>(2).as_str() { "YES" => true, _ => false },
            is_primary_key: r.get(3),
            default_value: {
                let val: Option<String> = r.get(4);
                val
            },
        })
        .collect())
}

pub async fn execute_query(client: &Client, sql: &str) -> Result<(Vec<ColumnDef>, Vec<Vec<String>>, String), String> {
    let start = std::time::Instant::now();

    let rows = client
        .query(sql, &[])
        .await
        .map_err(|e| format!("Query error: {}", e))?;

    let elapsed = start.elapsed();

    if rows.is_empty() {
        return Ok((
            Vec::new(),
            Vec::new(),
            format!("Query OK ({} ms)", elapsed.as_millis()),
        ));
    }

    // Build column definitions from the first row
    let columns: Vec<ColumnDef> = rows[0]
        .columns()
        .iter()
        .map(|c| ColumnDef {
            name: c.name().to_string(),
        })
        .collect();

    // Convert rows to string vectors
    let data: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            (0..columns.len())
                .map(|i| {
                    let val: Option<&str> = row.try_get::<_, &str>(i).ok();
                    val.unwrap_or("NULL").to_string()
                })
                .collect()
        })
        .collect();

    let status_msg = format!("{} rows in {} ms", data.len(), elapsed.as_millis());

    Ok((columns, data, status_msg))
}
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 5: AppState and main render entry

**Files:**
- Create: `src/app.rs`
- Create: `src/ui/mod.rs`

- [ ] **Step 1: Write app.rs**

```rust
use crate::types::*;
use crate::db;

pub struct App {
    pub state: AppState,
    pub db_client: Option<tokio_postgres::Client>,
}

impl App {
    pub fn new(config: &crate::cli::ConnectionConfig) -> Self {
        let status = StatusState {
            host: config.host.clone(),
            port: config.port,
            db_name: config.dbname.clone(),
            ..Default::default()
        };

        Self {
            state: AppState {
                status,
                ..Default::default()
            },
            db_client: None,
        }
    }

    pub async fn connect(&mut self, config: &ConnectionConfig) {
        match db::connect(config).await {
            Ok((client, version)) => {
                self.state.status.connected = true;
                self.state.status.version = version;
                self.state.status.error_message = None;
                self.db_client = Some(client);
            }
            Err(e) => {
                self.state.status.connected = false;
                self.state.status.error_message = Some(e);
            }
        }
    }

    pub fn has_db(&self) -> bool {
        self.db_client.is_some()
    }

    pub fn client(&self) -> &tokio_postgres::Client {
        self.db_client.as_ref().expect("DB not connected")
    }
}
```

- [ ] **Step 2: Write ui/mod.rs**

```rust
use ratatui::{
    Frame,
    layout::{Layout, Direction, Constraint, Rect},
    style::{Style, Color},
    widgets::{Block, Borders, BorderType, Paragraph, Tabs, List, ListItem, Clear},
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

/// Get border style based on whether this panel is active
pub fn panel_border_style(is_active: bool) -> Style {
    if is_active {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    }
}

pub fn render(frame: &mut Frame, state: &AppState) {
    // Main vertical split: top area + status bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(frame.area());

    // Status bar at bottom
    render_status(frame, chunks[1], &state.status);

    // Main area: sidebar (30%) | right panel (70%)
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(chunks[0]);

    // Sidebar
    render_sidebar(frame, main_chunks[0], &state.sidebar, state.active_panel == Panel::Sidebar);

    // Right side: editor (50%) | results (50%)
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    render_editor(frame, right_chunks[0], &state.editor, state.active_panel == Panel::Editor);
    render_results(frame, right_chunks[1], &state.results, state.active_panel == Panel::Results);
}
```

- [ ] **Step 3: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 6: Editor render

**Files:**
- Create: `src/ui/editor.rs`

- [ ] **Step 1: Write editor.rs**

```rust
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color},
    widgets::{Block, Borders, Paragraph, Wrap},
    text::{Line, Span},
};
use crate::types::EditorState;
use super::panel_border_style;

pub fn render_editor(frame: &mut Frame, area: Rect, editor: &EditorState, is_active: bool) {
    let block = Block::default()
        .title(" SQL Editor ")
        .borders(Borders::ALL)
        .border_style(panel_border_style(is_active));

    let inner = block.inner(area);

    // Build lines with line numbers
    let max_line_num = editor.lines.len();
    let line_num_width = max_line_num.to_string().len().max(3);

    let text: Vec<Line> = editor
        .lines
        .iter()
        .enumerate()
        .skip(editor.scroll_offset as usize)
        .take(inner.height as usize - 1)
        .map(|(i, line)| {
            let line_num = format!("{:>width$}│ ", i + 1, width = line_num_width);
            Line::from(vec![
                Span::styled(line_num, Style::default().fg(Color::DarkGray)),
                Span::raw(line),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(text)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 7: Sidebar render

**Files:**
- Create: `src/ui/sidebar.rs`

- [ ] **Step 1: Write sidebar.rs**

```rust
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::{Block, Borders, Paragraph, Wrap},
    text::{Line, Span},
};
use crate::types::*;
use super::panel_border_style;

pub fn render_sidebar(frame: &mut Frame, area: Rect, sidebar: &SidebarState, is_active: bool) {
    let block = Block::default()
        .title(" Schemas ")
        .borders(Borders::ALL)
        .border_style(panel_border_style(is_active));

    let inner = block.inner(area);
    let mut lines: Vec<Line> = Vec::new();

    // Build schema tree lines
    if sidebar.schemas.is_empty() {
        lines.push(Line::from(Span::styled(
            " No connection or loading...",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for (i, schema) in sidebar.schemas.iter().enumerate() {
            let is_expanded = sidebar.expanded_schemas.contains(&schema.name);
            let selected = sidebar.selected_schema == Some(i) && sidebar.selected_table.is_none();

            let prefix = if is_expanded { "▼ " } else { "▶ " };
            let schema_style = if selected && is_active {
                Style::default().fg(Color::Black).bg(Color::Cyan)
            } else {
                Style::default().fg(Color::Green)
            };

            lines.push(Line::from(Span::styled(
                format!("{}{}", prefix, schema.name),
                schema_style,
            )));

            if is_expanded {
                for (j, table) in schema.tables.iter().enumerate() {
                    let is_selected = sidebar.selected_table == Some((i, j));
                    let table_style = if is_selected && is_active {
                        Style::default().fg(Color::Black).bg(Color::Cyan)
                    } else {
                        Style::default().fg(Color::White)
                    };

                    lines.push(Line::from(Span::styled(
                        format!("  ├─ {}", table),
                        table_style,
                    )));
                }
            }
        }
    }

    // Add table details if available
    if let Some(details) = &sidebar.table_details {
        // Add a spacer
        lines.push(Line::from(""));

        // Column details header
        let selected_table_name = sidebar
            .selected_schema
            .and_then(|si| sidebar.schemas.get(si))
            .and_then(|s| {
                sidebar
                    .selected_table
                    .and_then(|(_, ti)| s.tables.get(ti))
            })
            .cloned()
            .unwrap_or_default();

        lines.push(Line::from(Span::styled(
            format!("┌─ {} ─────────────────", selected_table_name),
            Style::default().fg(Color::Yellow),
        )));

        for col in details {
            let pk_mark = if col.is_primary_key { " PK" } else { "" };
            let nullable_mark = if col.is_nullable { "" } else { " NN" };
            let extra = format!("{}{}", pk_mark, nullable_mark);

            let col_line = format!(
                " │ {:<16} {:<12}{}",
                col.name,
                col.data_type,
                if extra.is_empty() { String::new() } else { format!(" [{}]", extra) }
            );
            lines.push(Line::from(Span::raw(col_line)));
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(block)
        .scroll((sidebar.scroll_offset, 0));

    frame.render_widget(paragraph, area);
}
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 8: Results render (table + tabs)

**Files:**
- Create: `src/ui/results.rs`

- [ ] **Step 1: Write results.rs**

```rust
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::{Block, Borders, Paragraph, Tabs, Table, Row, Cell},
    text::{Line, Span},
};
use crate::types::*;
use super::panel_border_style;

pub fn render_results(frame: &mut Frame, area: Rect, results: &ResultsState, is_active: bool) {
    let border_style = panel_border_style(is_active);

    let block = Block::default()
        .title(" Results ")
        .borders(Borders::ALL)
        .border_style(border_style);

    if results.tabs.is_empty() {
        let paragraph = Paragraph::new(Line::from(Span::styled(
            " Run a query to see results",
            Style::default().fg(Color::DarkGray),
        )))
        .block(block);
        frame.render_widget(paragraph, area);
        return;
    }

    let active_tab = &results.tabs[results.active_tab];
    let inner = block.inner(area);

    // Render tabs at top
    let tab_titles: Vec<Line> = results
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            if i == results.active_tab {
                Line::from(Span::styled(
                    format!(" {} ", tab.title),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ))
            } else {
                Line::from(Span::styled(
                    format!(" {} ", tab.title),
                    Style::default().fg(Color::DarkGray),
                ))
            }
        })
        .collect();

    let tabs_widget = Tabs::new(tab_titles)
        .select(results.active_tab)
        .style(Style::default());

    let tabs_height = 1u16;
    let table_area = Rect {
        y: inner.y + tabs_height,
        height: inner.height.saturating_sub(tabs_height + 1), // -1 for status line
        ..inner
    };
    let status_area = Rect {
        y: inner.y + inner.height.saturating_sub(1),
        height: 1,
        x: inner.x,
        width: inner.width,
    };

    // Render tabs
    frame.render_widget(tabs_widget, Rect {
        y: inner.y,
        height: tabs_height,
        x: inner.x,
        width: inner.width,
    });

    // Render table if there are columns
    if !active_tab.columns.is_empty() && !active_tab.rows.is_empty() {
        let visible_cols = active_tab.columns.len();
        let start_col = active_tab.scroll_x as usize;
        let end_col = (start_col + table_area.width as usize).min(visible_cols);

        // Build header
        let header_cells: Vec<Cell> = active_tab.columns[start_col..end_col]
            .iter()
            .map(|c| {
                let display = if c.name.len() > 15 {
                    format!("{}..", &c.name[..13])
                } else {
                    c.name.clone()
                };
                Cell::from(Span::styled(display, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)))
            })
            .collect();

        let header = Row::new(header_cells).style(Style::default().bg(Color::Rgb(30, 30, 50)));

        // Build rows
        let start_row = active_tab.scroll_y as usize;
        let end_row = (start_row + table_area.height as usize - 1).min(active_tab.rows.len());

        let rows: Vec<Row> = active_tab.rows[start_row..end_row]
            .iter()
            .map(|row| {
                let cells: Vec<Cell> = row[start_col..end_col]
                    .iter()
                    .map(|val| {
                        let display = if val.len() > 20 {
                            format!("{}..", &val[..18])
                        } else {
                            val.clone()
                        };
                        Cell::from(Span::raw(display))
                    })
                    .collect();
                Row::new(cells)
            })
            .collect();

        let table = Table::new(rows)
            .header(header)
            .column_spacing(2)
            .widths(&vec![ratatui::layout::Constraint::Min(10); end_col - start_col]);

        frame.render_widget(table, table_area);

    } else if active_tab.columns.is_empty() && !active_tab.status_msg.is_empty() {
        // Show status message (e.g. "Query OK")
        let msg = Paragraph::new(Line::from(Span::styled(
            &active_tab.status_msg,
            Style::default().fg(Color::Green),
        )));
        frame.render_widget(msg, table_area);
    }

    // Render status line at bottom of results
    let status_text = if active_tab.rows.is_empty() {
        active_tab.status_msg.clone()
    } else {
        format!(
            "{} | rows {}-{} of {}",
            active_tab.status_msg,
            active_tab.scroll_y + 1,
            (active_tab.scroll_y + table_area.height.saturating_sub(1)).min(active_tab.rows.len() as u16),
            active_tab.rows.len()
        )
    };

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(status_text, Style::default().fg(Color::DarkGray)))),
        status_area,
    );

    // Render block border
    frame.render_widget(block, area);
}
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 9: Status bar

**Files:**
- Create: `src/ui/status.rs`

- [ ] **Step 1: Write status.rs**

```rust
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Color, Modifier},
    widgets::Paragraph,
    text::{Line, Span},
};
use crate::types::StatusState;

pub fn render_status(frame: &mut Frame, area: Rect, status: &StatusState) {
    let (icon, icon_color) = if status.connected {
        ("●", Color::Green)
    } else {
        ("✗", Color::Red)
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
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 10: Event handling

**Files:**
- Create: `src/event.rs`

- [ ] **Step 1: Write event.rs**

```rust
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

fn handle_sidebar_key(app: &mut AppState, key: KeyEvent) -> Action {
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
        KeyCode::Esc => Action::None, // maybe later
        _ => Action::None,
    }
}

fn handle_results_key(_app: &mut AppState, key: KeyEvent) -> Action {
    match (key.code, key.modifiers) {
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
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 11: Main entry point and event loop

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Write main.rs**

```rust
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
use tokio;

use app::App;
use cli::Cli;
use event::Action;
use types::*;

#[tokio::main]
async fn main() -> io::Result<()> {
    // Parse CLI args
    let cli = Cli::parse();
    let config = cli.to_connection_config();

    // Setup terminal
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize app
    let mut app = App::new(&config);
    app.connect(&config).await;

    // Load schemas if connected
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

    // Main event loop
    let res = run_app(&mut terminal, &mut app).await;

    // Cleanup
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
        // Render
        terminal.draw(|f| ui::render(f, &app.state))?;

        // Handle input
        if crossterm_event::poll(std::time::Duration::from_millis(100)).await? {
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

        // ── Panel switching ──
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

        // ── Sidebar navigation ──
        Action::MoveUp => {
            match app.state.active_panel {
                Panel::Sidebar => {
                    let sidebar = &mut app.state.sidebar;
                    if let Some((si, ti)) = sidebar.selected_table {
                        // Moving up in table list
                        if ti > 0 {
                            sidebar.selected_table = Some((si, ti - 1));
                            load_table_details(app, si, ti - 1).await;
                        } else {
                            // Move up to schema level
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
            if let Panel::Editor = app.state.active_panel {
                let editor = &mut app.state.editor;
                if editor.cursor_col > 0 {
                    editor.cursor_col -= 1;
                } else if editor.cursor_line > 0 {
                    editor.cursor_line -= 1;
                    editor.cursor_col = editor.lines[editor.cursor_line].len();
                }
            } else if let Panel::Results = app.state.active_panel {
                if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                    tab.scroll_x = tab.scroll_x.saturating_sub(1);
                }
            }
        }
        Action::MoveRight => {
            if let Panel::Editor = app.state.active_panel {
                let editor = &mut app.state.editor;
                let current_line_len = editor.lines[editor.cursor_line].len();
                if editor.cursor_col < current_line_len {
                    editor.cursor_col += 1;
                } else if editor.cursor_line + 1 < editor.lines.len() {
                    editor.cursor_line += 1;
                    editor.cursor_col = 0;
                }
            } else if let Panel::Results = app.state.active_panel {
                if let Some(tab) = app.state.results.tabs.get_mut(app.state.results.active_tab) {
                    tab.scroll_x += 1;
                }
            }
        }

        // ── Sidebar expand/select ──
        Action::Enter => {
            if let Panel::Sidebar = app.state.active_panel {
                let sidebar = &mut app.state.sidebar;
                if let Some(si) = sidebar.selected_schema {
                    let schema_name = &sidebar.schemas[si].name.clone();
                    if sidebar.expanded_schemas.contains(schema_name) {
                        // Schema already expanded - select first table or toggle
                        if sidebar.selected_table.is_none() {
                            if !sidebar.schemas[si].tables.is_empty() {
                                sidebar.selected_table = Some((si, 0));
                                load_table_details(app, si, 0).await;
                            }
                        }
                    } else {
                        // Expand schema - load tables
                        if let Some(client) = &app.db_client {
                            let schema_name = schema_name.clone();
                            let tables = db::load_tables(client, &schema_name).await.unwrap_or_default();
                            sidebar.schemas[si].tables = tables;
                            sidebar.expanded_schemas.insert(schema_name.clone());
                        }
                    }
                }
            }
        }
        Action::ExpandCollapse => {
            if let Panel::Sidebar = app.state.active_panel {
                let sidebar = &mut app.state.sidebar;
                if let Some((si, _)) = sidebar.selected_table {
                    // Going back from table to schema
                    sidebar.selected_table = None;
                } else if let Some(si) = sidebar.selected_schema {
                    let schema_name = &sidebar.schemas[si].name.clone();
                    if sidebar.expanded_schemas.contains(schema_name) {
                        sidebar.expanded_schemas.remove(schema_name);
                    }
                }
            }
        }

        // ── Editor actions ──
        Action::InsertChar(c) => {
            if let Panel::Editor = app.state.active_panel {
                let editor = &mut app.state.editor;
                let line = &mut editor.lines[editor.cursor_line];
                line.insert(editor.cursor_col, c);
                editor.cursor_col += 1;
            }
        }
        Action::BackspaceChar => {
            if let Panel::Editor = app.state.active_panel {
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
            if let Panel::Editor = app.state.active_panel {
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
            if let Panel::Editor = app.state.active_panel {
                let editor = &mut app.state.editor;
                let current_line = &editor.lines[editor.cursor_line];
                let new_line = current_line[editor.cursor_col..].to_string();
                editor.lines[editor.cursor_line] = current_line[..editor.cursor_col].to_string();
                editor.cursor_line += 1;
                editor.cursor_col = 0;
                editor.lines.insert(editor.cursor_line, new_line);
            }
        }

        // ── Execute SQL ──
        Action::ExecuteSql => {
            if let Panel::Editor = app.state.active_panel {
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

        // ── Results tab switching ──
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
                        app.state.sidebar.table_details = Some(columns);

                        // Also add a tab in results showing table structure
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

                        let tab_title = format!("\u{1f4cb} {}", table_name);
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
```

- [ ] **Step 2: Verify build**

Run: `cargo check`
Expected: Build succeeds

---

### Task 12: Integration - add pub use to types

- [ ] **Step 1: Fix any compilation issues**

Run: `cargo check`
Expected: Clean build with no warnings

- [ ] **Step 2: Run basic smoke test**

Run: `cargo build`
Expected: Binary builds successfully

```bash
./target/debug/pg_cli --help
```
Expected: Shows help text with connection options

---

### Task 13: Polish and edge cases

- [ ] **Step 1: Handle empty/no-results states gracefully**

In results.rs, when `active_tab.rows.is_empty()`, show the status message directly instead of trying to render a table.

- [ ] **Step 2: Ensure lines are properly truncated in sidebar when terminal is narrow**

In sidebar.rs, add truncation to schema/table names based on available width.

- [ ] **Step 3: Ensure Ctrl+C is handled to quit gracefully**

In main.rs event loop, add handling for `KeyCode::Char('c')` with Ctrl modifier.

Add to `handle_editor_key` and `handle_results_key`:
```rust
KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
```

- [ ] **Step 4: cargo check clean**

Run: `cargo check`
Expected: No warnings

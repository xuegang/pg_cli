# pg_tui V0.1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a working TUI PostgreSQL client with sidebar schema browser, multi-line SQL editor, result table display, and status bar.

**Architecture:** Modular MVC with ratatui widgets. Each UI panel is an independent widget. App holds all state and dispatches events. DB operations via tokio-postgres async queries.

**Tech Stack:** Rust, ratatui + crossterm, tokio, tokio-postgres, clap

---

## File Structure

```
pg_cli/
├── Cargo.toml
└── src/
    ├── main.rs              # Entry: clap parse → connect DB → run TUI
    ├── app.rs               # App state machine + event loop
    ├── types.rs             # Shared data types (SchemaInfo, QueryResult, AppMode, etc.)
    ├── db/
    │   ├── mod.rs           # DbManager: connect/disconnect/status
    │   └── query.rs         # load_schemas(), execute_query()
    └── ui/
        ├── mod.rs           # render_layout(): top-level layout orchestration
        ├── sidebar.rs       # SchemaTree widget
        ├── sql_input.rs     # SqlInput widget (multi-line editor)
        ├── result_table.rs  # ResultTable widget (scrollable table)
        └── status_bar.rs    # StatusBar widget
```

---

### Task 1: Project scaffold + Cargo.toml

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs` (minimal)
- Create: `src/lib.rs` (empty, for module structure)

- [ ] **Step 1: Write Cargo.toml**

```toml
[package]
name = "pg_tui"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "0.29"
crossterm = "0.28"
tokio = { version = "1", features = ["full"] }
tokio-postgres = "0.7"
clap = { version = "4", features = ["derive"] }
chrono = "0.4"   # for timestamp display in results

[[bin]]
name = "pg_tui"
path = "src/main.rs"
```

- [ ] **Step 2: Write minimal src/main.rs**

```rust
fn main() {
    println!("pg_tui v0.1");
}
```

- [ ] **Step 3: Write empty src/lib.rs**

```rust
// pg_tui library root
```

- [ ] **Step 4: Verify it compiles**

Run: `cargo check`
Expected: exit 0, no errors

- [ ] **Step 5: Commit**

```bash
git init && git add -A && git commit -m "chore: scaffold pg_tui project"
```

---

### Task 2: Shared types definition

**Files:**
- Create: `src/types.rs`

- [ ] **Step 1: Write all data types**

```rust
// src/types.rs
use std::time::Duration;

/// Which panel currently has focus
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Sidebar,
    SqlInput,
    Result,
}

/// Connection status indicator
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionStatus {
    Connected,
    Disconnected,
    Error(String),
}

/// Column metadata for sidebar tree
#[derive(Debug, Clone)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
}

/// Table metadata for sidebar tree
#[derive(Debug, Clone)]
pub struct TableInfo {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
}

/// Schema metadata for sidebar tree
#[derive(Debug, Clone)]
pub struct SchemaInfo {
    pub name: String,
    pub tables: Vec<TableInfo>,
}

/// A single query result set
#[derive(Debug, Clone)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub row_count: usize,
    pub duration: Duration,
    pub error: Option<String>,
}

/// Connection info displayed in status bar
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub status: ConnectionStatus,
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 3: Commit**

```bash
git add src/types.rs && git commit -m "feat: add shared data types"
```

---

### Task 3: CLI args + DB connection

**Files:**
- Create: `src/db/mod.rs`
- Modify: `src/main.rs`

- [ ] **Step 1: Write db/mod.rs — DbManager**

```rust
// src/db/mod.rs
use tokio_postgres::{Client, NoTls, Error};
use crate::types::{ConnectionInfo, ConnectionStatus};

pub struct DbManager {
    pub client: Option<Client>,
    pub info: ConnectionInfo,
}

impl DbManager {
    pub fn new(host: &str, port: u16, db: &str, user: &str) -> Self {
        Self {
            client: None,
            info: ConnectionInfo {
                host: host.to_string(),
                port,
                database: db.to_string(),
                user: user.to_string(),
                status: ConnectionStatus::Disconnected,
            },
        }
    }

    pub async fn connect(&mut self, password: Option<&str>) -> Result<(), String> {
        let conn_str = match password {
            Some(pwd) => format!(
                "host={} port={} dbname={} user={} password={}",
                self.info.host, self.info.port, self.info.database, self.info.user, pwd
            ),
            None => format!(
                "host={} port={} dbname={} user={}",
                self.info.host, self.info.port, self.info.database, self.info.user
            ),
        };

        match tokio_postgres::connect(&conn_str, NoTls).await {
            Ok((client, connection)) => {
                // Spawn connection handler
                tokio::spawn(async move {
                    if let Err(e) = connection.await {
                        eprintln!("Connection error: {}", e);
                    }
                });
                self.client = Some(client);
                self.info.status = ConnectionStatus::Connected;
                Ok(())
            }
            Err(e) => {
                self.info.status = ConnectionStatus::Error(e.to_string());
                Err(format!("Failed to connect: {}", e))
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }
}
```

- [ ] **Step 2: Update main.rs with clap args + connection**

```rust
// src/main.rs
mod types;
mod db;

use clap::Parser;
use db::DbManager;

#[derive(Parser, Debug)]
#[command(name = "pg_tui", about = "PostgreSQL TUI client")]
struct Args {
    #[arg(long, default_value = "localhost")]
    host: String,

    #[arg(long, default_value_t = 5432)]
    port: u16,

    #[arg(long)]
    db: String,

    #[arg(long)]
    user: String,

    #[arg(long)]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let mut db = DbManager::new(&args.host, args.port, &args.db, &args.user);
    db.connect(args.password.as_deref()).await
        .map_err(|e| { eprintln!("{}", e); std::process::exit(1); })?;

    println!("Connected to {}:{}/{}", args.host, args.port, args.db);
    println!("TUI starting...");

    Ok(())
}
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/db/mod.rs && git commit -m "feat: add CLI args and DB connection"
```

---

### Task 4: DB query layer — schema loading + SQL execution

**Files:**
- Create: `src/db/query.rs`
- Modify: `src/db/mod.rs`

- [ ] **Step 1: Write src/db/query.rs**

```rust
// src/db/query.rs
use std::time::Instant;
use tokio_postgres::Client;
use crate::types::{ColumnInfo, TableInfo, SchemaInfo, QueryResult};

/// Load schema/table/column tree from information_schema
pub async fn load_schemas(client: &Client) -> Result<Vec<SchemaInfo>, String> {
    let rows = client
        .query(
            "SELECT table_schema, table_name, column_name, data_type
             FROM information_schema.columns
             WHERE table_schema NOT IN ('pg_catalog', 'information_schema')
             ORDER BY table_schema, table_name, ordinal_position",
            &[],
        )
        .await
        .map_err(|e| format!("Failed to load schemas: {}", e))?;

    let mut schemas: Vec<SchemaInfo> = Vec::new();
    let mut current_schema: Option<SchemaInfo> = None;
    let mut current_table: Option<TableInfo> = None;

    for row in &rows {
        let schema_name: String = row.get("table_schema");
        let table_name: String = row.get("table_name");
        let col_name: String = row.get("column_name");
        let col_type: String = row.get("data_type");

        // New schema
        if current_schema.as_ref().map_or(true, |s: &SchemaInfo| s.name != schema_name) {
            if let Some(table) = current_table.take() {
                if let Some(ref mut s) = current_schema {
                    s.tables.push(table);
                }
            }
            if let Some(s) = current_schema.take() {
                schemas.push(s);
            }
            current_schema = Some(SchemaInfo {
                name: schema_name.clone(),
                tables: Vec::new(),
            });
        }

        // New table within current schema
        if current_table.as_ref().map_or(true, |t: &TableInfo| t.name != table_name) {
            if let Some(table) = current_table.take() {
                if let Some(ref mut s) = current_schema {
                    s.tables.push(table);
                }
            }
            current_table = Some(TableInfo {
                name: table_name.clone(),
                columns: Vec::new(),
            });
        }

        // Add column
        if let Some(ref mut t) = current_table {
            t.columns.push(ColumnInfo {
                name: col_name,
                data_type: col_type,
            });
        }
    }

    // Flush remaining
    if let Some(table) = current_table.take() {
        if let Some(ref mut s) = current_schema {
            s.tables.push(table);
        }
    }
    if let Some(s) = current_schema.take() {
        schemas.push(s);
    }

    Ok(schemas)
}

/// Execute SQL and return results
pub async fn execute_query(client: &Client, sql: &str) -> QueryResult {
    let start = Instant::now();

    // Trim and ignore empty/whitespace-only queries
    let trimmed = sql.trim();
    if trimmed.is_empty() {
        return QueryResult {
            columns: vec![],
            rows: vec![],
            row_count: 0,
            duration: start.elapsed(),
            error: None,
        };
    }

    match client.query(trimmed, &[]).await {
        Ok(rows) => {
            let duration = start.elapsed();
            if rows.is_empty() {
                return QueryResult {
                    columns: vec![],
                    rows: vec![],
                    row_count: 0,
                    duration,
                    error: None,
                };
            }

            // Extract column names
            let columns: Vec<String> = rows[0]
                .columns()
                .iter()
                .map(|c| c.name().to_string())
                .collect();

            // Extract row data (limit to 1000 rows)
            let max_rows = rows.len().min(1000);
            let mut result_rows: Vec<Vec<String>> = Vec::with_capacity(max_rows);

            for row in rows.iter().take(max_rows) {
                let mut values = Vec::with_capacity(columns.len());
                for col_name in &columns {
                    let val: Option<String> = row.try_get(col_name.as_str()).unwrap_or(None);
                    values.push(val.unwrap_or_else(|| "NULL".to_string()));
                }
                result_rows.push(values);
            }

            QueryResult {
                columns,
                rows: result_rows,
                row_count: max_rows,
                duration,
                error: None,
            }
        }
        Err(e) => {
            let duration = start.elapsed();
            QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                duration,
                error: Some(e.to_string()),
            }
        }
    }
}
```

- [ ] **Step 2: Expose query module from db/mod.rs**

Add to `src/db/mod.rs`:
```rust
pub mod query;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/db/query.rs src/db/mod.rs && git commit -m "feat: add query layer for schema loading and SQL execution"
```

---

### Task 5: Status bar widget

**Files:**
- Create: `src/ui/status_bar.rs`
- Create: `src/ui/mod.rs` (minimal)

- [ ] **Step 1: Write src/ui/status_bar.rs**

```rust
// src/ui/status_bar.rs
use ratatui::{
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::types::{ConnectionInfo, ConnectionStatus};

pub fn render_status_bar(frame: &mut Frame, area: Rect, info: &ConnectionInfo) {
    let (status_icon, status_color) = match &info.status {
        ConnectionStatus::Connected => ("●", Color::Green),
        ConnectionStatus::Disconnected => ("○", Color::Yellow),
        ConnectionStatus::Error(_) => ("✕", Color::Red),
    };

    let status_span = Span::styled(
        format!("{} {}", status_icon,
            match &info.status {
                ConnectionStatus::Connected => "Connected".to_string(),
                ConnectionStatus::Disconnected => "Disconnected".to_string(),
                ConnectionStatus::Error(e) => format!("Error: {}", e),
            }
        ),
        Style::default().fg(status_color),
    );

    let conn_span = Span::styled(
        format!(" {}:{} ", info.host, info.port),
        Style::default().fg(Color::Cyan),
    );

    let db_span = Span::styled(
        format!(" {}", info.database),
        Style::default().fg(Color::Yellow),
    );

    let bar = Paragraph::new(Line::from(vec![
        status_span,
        Span::raw(" |"),
        conn_span,
        Span::raw("|"),
        db_span,
    ]))
    .style(Style::default().bg(Color::DarkGray).fg(Color::White))
    .block(Block::default());

    frame.render_widget(bar, area);
}
```

- [ ] **Step 2: Write src/ui/mod.rs**

```rust
// src/ui/mod.rs
pub mod status_bar;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/ui/status_bar.rs src/ui/mod.rs && git commit -m "feat: add status bar widget"
```

---

### Task 6: SQL input widget

**Files:**
- Create: `src/ui/sql_input.rs`
- Modify: `src/ui/mod.rs`

- [ ] **Step 1: Write src/ui/sql_input.rs**

```rust
// src/ui/sql_input.rs
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct SqlInput {
    pub buffer: String,
    pub cursor: usize,     // byte offset in buffer
}

impl SqlInput {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            cursor: 0,
        }
    }

    pub fn insert_char(&mut self, ch: char) {
        self.buffer.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
    }

    pub fn delete_backward(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor].chars().next_back().unwrap();
            let prev_len = prev.len_utf8();
            let start = self.cursor - prev_len;
            self.buffer.drain(start..self.cursor);
            self.cursor = start;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.cursor < self.buffer.len() {
            let ch = self.buffer[self.cursor..].chars().next().unwrap();
            self.buffer.drain(self.cursor..self.cursor + ch.len_utf8());
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            let prev = self.buffer[..self.cursor].chars().next_back().unwrap();
            self.cursor -= prev.len_utf8();
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor < self.buffer.len() {
            let ch = self.buffer[self.cursor..].chars().next().unwrap();
            self.cursor += ch.len_utf8();
        }
    }

    pub fn move_cursor_up(&mut self) {
        // Simple: move to start of previous line
        if let Some(prev_newline) = self.buffer[..self.cursor].rfind('\n') {
            self.cursor = prev_newline;
        } else {
            self.cursor = 0;
        }
    }

    pub fn move_cursor_down(&mut self) {
        // Simple: move to start of next line
        if let Some(next_newline) = self.buffer[self.cursor..].find('\n') {
            self.cursor += next_newline + 1;
        } else {
            self.cursor = self.buffer.len();
        }
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.cursor = 0;
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let block = Block::default()
            .title(" SQL Input ")
            .borders(Borders::ALL)
            .border_style(border_style);

        let inner = block.inner(area);

        // Determine visible scroll offset
        let lines: Vec<&str> = self.buffer.lines().collect();
        let cursor_line = self.buffer[..self.cursor].matches('\n').count();
        let visible_height = inner.height as usize;

        let scroll_offset = if cursor_line >= visible_height {
            cursor_line - visible_height + 1
        } else {
            0
        };

        // Build visible lines
        let text: Vec<Line> = lines
            .iter()
            .skip(scroll_offset)
            .take(visible_height)
            .map(|l| Line::from(Span::raw(*l)))
            .collect();

        let paragraph = Paragraph::new(text).block(block.clone());

        frame.render_widget(block, area);
        frame.render_widget(paragraph, inner);

        // TODO: render cursor position if focused
    }
}
```

- [ ] **Step 2: Wire into ui/mod.rs**

```rust
pub mod sql_input;
pub mod status_bar;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/ui/sql_input.rs src/ui/mod.rs && git commit -m "feat: add SQL input widget with basic editing"
```

---

### Task 7: Result table widget with scrolling

**Files:**
- Create: `src/ui/result_table.rs`
- Modify: `src/ui/mod.rs`

- [ ] **Step 1: Write src/ui/result_table.rs**

```rust
// src/ui/result_table.rs
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Row, Table, TableState},
    Frame,
};
use crate::types::QueryResult;

pub struct ResultTable {
    pub state: TableState,
    pub scroll_col: u16,    // horizontal scroll offset (in columns)
}

impl ResultTable {
    pub fn new() -> Self {
        Self {
            state: TableState::default(),
            scroll_col: 0,
        }
    }

    pub fn scroll_up(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        if i > 0 {
            self.state.select(Some(i - 1));
        }
    }

    pub fn scroll_down(&mut self, max: usize) {
        let i = self.state.selected().unwrap_or(0);
        if i + 1 < max {
            self.state.select(Some(i + 1));
        }
    }

    pub fn scroll_left(&mut self) {
        self.scroll_col = self.scroll_col.saturating_sub(1);
    }

    pub fn scroll_right(&mut self) {
        self.scroll_col = self.scroll_col.saturating_add(1);
    }

    pub fn page_up(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        self.state.select(Some(i.saturating_sub(10)));
    }

    pub fn page_down(&mut self, max: usize) {
        let i = self.state.selected().unwrap_or(0);
        self.state.select(Some((i + 10).min(max.saturating_sub(1))));
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, result: &QueryResult, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let header_style = Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD);

        // If error, show error message
        if let Some(ref err) = result.error {
            let block = Block::default()
                .borders(Borders::ALL)
                .title(" Result ")
                .border_style(border_style);
            let text = Line::from(Span::styled(err, Style::default().fg(Color::Red)));
            let para = ratatui::widgets::Paragraph::new(text)
                .block(block.clone())
                .style(Style::default().bg(Color::Black));
            frame.render_widget(block, area);
            frame.render_widget(para, block.inner(area));
            return;
        }

        // Determine visible columns based on scroll_col and available width
        let visible_cols = if result.columns.is_empty() {
            0
        } else {
            // Calculate column widths (min 12 chars, max based on content)
            let widths: Vec<usize> = result
                .columns
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let max_content = result
                        .rows
                        .iter()
                        .map(|r| r.get(i).map(|v| v.len()).unwrap_or(0))
                        .max()
                        .unwrap_or(0);
                    (name.len().max(max_content).min(30) + 2).max(8)
                })
                .collect();

            // Figure out which columns fit from scroll_col
            let mut start = self.scroll_col as usize;
            if start >= widths.len() {
                start = widths.len().saturating_sub(1);
            }

            start..widths.len()
        };

        // Build header
        let header_cells: Vec<Cell> = result.columns[visible_cols.clone()]
            .iter()
            .map(|name| Cell::from(Span::styled(name.clone(), header_style)))
            .collect();

        let header = Row::new(header_cells)
            .style(Style::default().bg(Color::DarkGray))
            .height(1);

        // Build rows
        let rows: Vec<Row> = result
            .rows
            .iter()
            .map(|row| {
                let cells: Vec<Cell> = row[visible_cols.clone()]
                    .iter()
                    .map(|v| Cell::from(Span::raw(v.clone())))
                    .collect();
                Row::new(cells).height(1)
            })
            .collect();

        let col_widths: Vec<ratatui::layout::Constraint> = result.columns[visible_cols.clone()]
            .iter()
            .map(|c| ratatui::layout::Constraint::Length(c.len().max(12) as u16))
            .collect();

        let title = format!(
            " Result ({} rows in {:?}) ",
            result.row_count, result.duration
        );

        let table = Table::new(rows, col_widths)
            .header(header)
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(border_style),
            )
            .highlight_style(Style::default().fg(Color::Yellow).bg(Color::DarkGray));

        frame.render_stateful_widget(table, area, &mut self.state);
    }
}
```

- [ ] **Step 2: Wire into ui/mod.rs**

```rust
pub mod result_table;
pub mod sql_input;
pub mod status_bar;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/ui/result_table.rs src/ui/mod.rs && git commit -m "feat: add result table widget with scroll support"
```

---

### Task 8: Sidebar schema tree widget

**Files:**
- Create: `src/ui/sidebar.rs`
- Modify: `src/ui/mod.rs`

- [ ] **Step 1: Write src/ui/sidebar.rs**

```rust
// src/ui/sidebar.rs
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};
use crate::types::SchemaInfo;

pub struct SchemaTree {
    pub state: ListState,
    pub expanded_schemas: Vec<bool>,  // parallel to schemas
    pub expanded_tables: Vec<Vec<bool>>,  // [schema_idx][table_idx]
    items: Vec<ListItem<'static>>,    // cached display items
}

impl SchemaTree {
    pub fn new() -> Self {
        Self {
            state: ListState::default(),
            expanded_schemas: Vec::new(),
            expanded_tables: Vec::new(),
            items: Vec::new(),
        }
    }

    pub fn set_schemas(&mut self, schemas: &[SchemaInfo]) {
        self.expanded_schemas = vec![false; schemas.len()];
        self.expanded_tables = schemas
            .iter()
            .map(|s| vec![false; s.tables.len()])
            .collect();
        self.rebuild_items(schemas);
        if !self.items.is_empty() {
            self.state.select(Some(0));
        }
    }

    fn rebuild_items(&mut self, schemas: &[SchemaInfo]) {
        let mut items = Vec::new();

        for (si, schema) in schemas.iter().enumerate() {
            // Schema line
            let prefix = if self.expanded_schemas[si] { "▼ " } else { "▶ " };
            items.push(ListItem::new(Line::from(Span::styled(
                format!("{}{}", prefix, schema.name),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::Bold),
            ))));

            if self.expanded_schemas[si] {
                for (ti, table) in schema.tables.iter().enumerate() {
                    let t_prefix = if self.expanded_tables[si][ti] { "▼ " } else { "▶ " };
                    items.push(ListItem::new(Line::from(Span::styled(
                        format!("  {} {}",
                            t_prefix,
                            table.name,
                        ),
                        Style::default().fg(Color::Cyan),
                    ))));

                    if self.expanded_tables[si][ti] {
                        for col in &table.columns {
                            items.push(ListItem::new(Line::from(Span::styled(
                                format!("    {}: {}", col.name, col.data_type),
                                Style::default().fg(Color::DarkGray),
                            ))));
                        }
                    }
                }
            }
        }

        self.items = items;
    }

    pub fn toggle_current(&mut self, schemas: &[SchemaInfo]) -> Option<String> {
        let selected = self.state.selected()?;
        let mut idx = 0;

        for (si, schema) in schemas.iter().enumerate() {
            // Schema item
            if idx == selected {
                self.expanded_schemas[si] = !self.expanded_schemas[si];
                self.rebuild_items(schemas);
                return None;
            }
            idx += 1;

            if self.expanded_schemas[si] {
                for (ti, _) in schema.tables.iter().enumerate() {
                    if idx == selected {
                        self.expanded_tables[si][ti] = !self.expanded_tables[si][ti];
                        self.rebuild_items(schemas);

                        if self.expanded_tables[si][ti] {
                            // Table was just expanded → return its name for auto-query
                            return Some(schema.tables[ti].name.clone());
                        }
                        return None;
                    }
                    idx += 1;

                    if self.expanded_tables[si][ti] {
                        idx += schema.tables[ti].columns.len();
                    }
                }
            }
        }

        None
    }

    pub fn select_table_name(&self, schemas: &[SchemaInfo]) -> Option<String> {
        let selected = self.state.selected()?;
        let mut idx = 0;

        for schema in schemas.iter() {
            idx += 1; // schema row

            if self.expanded_schemas.iter().any(|&e| e) {
                for table in schema.tables.iter() {
                    if idx == selected {
                        return Some(table.name.clone());
                    }
                    idx += 1;
                    // skip columns if expanded (we don't track which exactly, skip all)
                }
            }
        }
        None
    }

    pub fn navigate_up(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        if i > 0 {
            self.state.select(Some(i - 1));
        }
    }

    pub fn navigate_down(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        if i + 1 < self.items.len() {
            self.state.select(Some(i + 1));
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let list = List::new(self.items.clone())
            .block(
                Block::default()
                    .title(" Schemas ")
                    .borders(Borders::ALL)
                    .border_style(border_style),
            )
            .highlight_style(Style::default().fg(Color::Yellow).bg(Color::DarkGray));

        frame.render_stateful_widget(list, area, &mut self.state);
    }
}
```

- [ ] **Step 2: Wire into ui/mod.rs**

```rust
pub mod result_table;
pub mod sidebar;
pub mod sql_input;
pub mod status_bar;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 4: Commit**

```bash
git add src/ui/sidebar.rs src/ui/mod.rs && git commit -m "feat: add sidebar schema tree widget"
```

---

### Task 9: Main UI layout orchestration

**Files:**
- Modify: `src/ui/mod.rs`

- [ ] **Step 1: Write the layout render function in ui/mod.rs**

```rust
// src/ui/mod.rs
pub mod result_table;
pub mod sidebar;
pub mod sql_input;
pub mod status_bar;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    Frame,
};
use crate::types::{AppMode, ConnectionInfo, QueryResult, SchemaInfo};
use self::{sidebar::SchemaTree, sql_input::SqlInput, result_table::ResultTable};

/// Render the entire TUI layout
pub fn render_layout(
    frame: &mut Frame,
    mode: AppMode,
    schemas: &[SchemaInfo],
    sidebar: &mut SchemaTree,
    sql_input: &mut SqlInput,
    result_table: &mut ResultTable,
    query_result: &Option<QueryResult>,
    conn_info: &ConnectionInfo,
) {
    // Overall vertical split: main area + status bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(1),   // status bar
        ])
        .split(frame.area());

    // Main area horizontal split: sidebar + right panel
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),  // sidebar
            Constraint::Percentage(75),  // right panel
        ])
        .split(chunks[0]);

    // Right panel vertical split: SQL input + result table
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),  // SQL input
            Constraint::Percentage(70),  // Result table
        ])
        .split(main_chunks[1]);

    // Render each panel
    sidebar.render(frame, main_chunks[0], mode == AppMode::Sidebar);
    sql_input.render(frame, right_chunks[0], mode == AppMode::SqlInput);
    result_table.render(frame, right_chunks[1], query_result.as_ref().unwrap_or(&QueryResult {
        columns: vec![],
        rows: vec![],
        row_count: 0,
        duration: std::time::Duration::from_secs(0),
        error: None,
    }), mode == AppMode::Result);
    status_bar::render_status_bar(frame, chunks[1], conn_info);
}
```

Note: The default QueryResult for empty state is a bit verbose inline. We'll live with it for now.

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 3: Commit**

```bash
git add src/ui/mod.rs && git commit -m "feat: add main layout orchestration"
```

---

### Task 10: App state machine and event loop

**Files:**
- Create: `src/app.rs`

- [ ] **Step 1: Write src/app.rs**

```rust
// src/app.rs
use std::time::Duration;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use tokio::sync::mpsc;

use crate::db::query;
use crate::db::DbManager;
use crate::types::*;
use crate::ui;

pub struct App {
    pub mode: AppMode,
    pub db: DbManager,
    pub schemas: Vec<SchemaInfo>,
    pub sql_input: ui::sql_input::SqlInput,
    pub sidebar: ui::sidebar::SchemaTree,
    pub result_table: ui::result_table::ResultTable,
    pub query_result: Option<QueryResult>,
    pub running: bool,
}

impl App {
    pub fn new(db: DbManager) -> Self {
        Self {
            mode: AppMode::SqlInput,
            db,
            schemas: Vec::new(),
            sql_input: ui::sql_input::SqlInput::new(),
            sidebar: ui::sidebar::SchemaTree::new(),
            result_table: ui::result_table::ResultTable::new(),
            query_result: None,
            running: true,
        }
    }

    /// Load schemas and tables after connecting
    pub async fn load_initial_data(&mut self) {
        if let Some(ref client) = self.db.client {
            match query::load_schemas(client).await {
                Ok(schemas) => {
                    self.schemas = schemas;
                    // Update sidebar with loaded schemas
                    let schemas_clone = self.schemas.clone();
                    self.sidebar.set_schemas(&schemas_clone);
                }
                Err(e) => {
                    self.query_result = Some(QueryResult {
                        columns: vec![],
                        rows: vec![],
                        row_count: 0,
                        duration: Duration::from_secs(0),
                        error: Some(e),
                    });
                }
            }
        }
    }

    /// Execute the current SQL buffer
    pub async fn execute_current_sql(&mut self) {
        let sql = self.sql_input.buffer.clone();
        if sql.trim().is_empty() {
            return;
        }

        if let Some(ref client) = self.db.client {
            let result = query::execute_query(client, &sql).await;
            self.query_result = Some(result);
            // Reset table scroll state
            self.result_table.state.select(Some(0));
            self.result_table.scroll_col = 0;
        }
    }

    /// Handle a single key event
    pub fn handle_key(&mut self, key: KeyCode) {
        match self.mode {
            AppMode::Sidebar => match key {
                KeyCode::Up => self.sidebar.navigate_up(),
                KeyCode::Down => self.sidebar.navigate_down(),
                KeyCode::Enter => {
                    let _ = self.sidebar.toggle_current(&self.schemas);
                }
                _ => {}
            },
            AppMode::SqlInput => match key {
                KeyCode::Char(ch) => self.sql_input.insert_char(ch),
                KeyCode::Backspace => self.sql_input.delete_backward(),
                KeyCode::Delete => self.sql_input.delete_forward(),
                KeyCode::Left => self.sql_input.move_cursor_left(),
                KeyCode::Right => self.sql_input.move_cursor_right(),
                KeyCode::Up => self.sql_input.move_cursor_up(),
                KeyCode::Down => self.sql_input.move_cursor_down(),
                KeyCode::Enter => self.sql_input.insert_char('\n'),
                _ => {}
            },
            AppMode::Result => match key {
                KeyCode::Up => self.result_table.scroll_up(),
                KeyCode::Down => self.result_table.scroll_down(
                    self.query_result.as_ref().map(|r| r.rows.len()).unwrap_or(0)
                ),
                KeyCode::Left => self.result_table.scroll_left(),
                KeyCode::Right => self.result_table.scroll_right(),
                KeyCode::PageUp => self.result_table.page_up(),
                KeyCode::PageDown => self.result_table.page_down(
                    self.query_result.as_ref().map(|r| r.rows.len()).unwrap_or(0)
                ),
                _ => {}
            },
        }
    }
}

/// Run the TUI event loop
pub async fn run_tui(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    // Channel for sending events from reader thread to main loop
    let (tx, mut rx) = mpsc::unbounded_channel::<Event>();

    // Spawn event reader thread
    std::thread::spawn(move || {
        loop {
            match event::read() {
                Ok(evt) => {
                    if tx.send(evt).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    // Load initial data
    app.load_initial_data().await;

    // Main loop
    while app.running {
        // Render
        terminal.draw(|frame| {
            ui::render_layout(
                frame,
                app.mode,
                &app.schemas,
                &mut app.sidebar,
                &mut app.sql_input,
                &mut app.result_table,
                &app.query_result,
                &app.db.info,
            );
        })?;

        // Wait for next event (with timeout to allow async ops)
        let event = tokio::time::timeout(Duration::from_millis(100), rx.recv()).await;

        match event {
            Ok(Some(Event::Key(key_event))) => {
                match (key_event.code, key_event.modifiers) {
                    (KeyCode::Tab, _) => {
                        // Cycle focus mode
                        app.mode = match app.mode {
                            AppMode::Sidebar => AppMode::SqlInput,
                            AppMode::SqlInput => AppMode::Result,
                            AppMode::Result => AppMode::Sidebar,
                        };
                    }
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                        app.running = false;
                    }
                    (KeyCode::Enter, KeyModifiers::CONTROL) if app.mode == AppMode::SqlInput => {
                        app.execute_current_sql().await;
                    }
                    _ => {
                        app.handle_key(key_event.code);
                    }
                }
            }
            Ok(Some(Event::Resize(_, _))) => {
                // Terminal resize - ratatui handles this
            }
            Ok(None) => {
                // Channel closed
                app.running = false;
            }
            Err(_) => {
                // Timeout - continue loop (allows checking async state)
            }
            _ => {}
        }
    }

    // Cleanup
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 3: Commit**

```bash
git add src/app.rs && git commit -m "feat: add app state machine and TUI event loop"
```

---

### Task 11: Wire everything together in main.rs

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Update src/main.rs to use App**

```rust
// src/main.rs
mod app;
mod db;
mod types;
mod ui;

use clap::Parser;
use db::DbManager;
use app::App;

#[derive(Parser, Debug)]
#[command(name = "pg_tui", about = "PostgreSQL TUI client")]
struct Args {
    #[arg(long, default_value = "localhost")]
    host: String,

    #[arg(long, default_value_t = 5432)]
    port: u16,

    #[arg(long)]
    db: String,

    #[arg(long)]
    user: String,

    #[arg(long)]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let mut db = DbManager::new(&args.host, args.port, &args.db, &args.user);
    db.connect(args.password.as_deref()).await
        .map_err(|e| { eprintln!("{}", e); std::process::exit(1); })?;

    let mut app = App::new(db);

    if let Err(e) = app::run_tui(&mut app).await {
        eprintln!("Error: {}", e);
    }

    Ok(())
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: exit 0

- [ ] **Step 3: Verify no warnings (or minimal acceptable ones)**

Run: `cargo check 2>&1`
Expected: no errors, warnings only for unused code (accept dead_code for now)

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/lib.rs && git commit -m "feat: wire main.rs into App event loop"
```

---

### Task 12: Smoke test — run against a real DB

- [ ] **Step 1: Start a local PostgreSQL or check one is running**

```bash
# Check if postgres is running
pg_isready 2>/dev/null || echo "No local PG found"
```

If no local PG: `brew services start postgresql@16` or equivalent.

- [ ] **Step 2: Create test database**

```bash
createdb pg_tui_test
psql -d pg_tui_test -c "CREATE TABLE users (id SERIAL PRIMARY KEY, name TEXT, email TEXT, created_at TIMESTAMP DEFAULT NOW());"
psql -d pg_tui_test -c "INSERT INTO users (name, email) VALUES ('Alice', 'alice@test.com'), ('Bob', 'bob@test.com');"
```

- [ ] **Step 3: Run pg_tui against test DB**

```bash
cargo run -- --host localhost --port 5432 --db pg_tui_test --user $(whoami)
```

Expected: TUI opens showing connection, sidebar with public schema and users table.

- [ ] **Step 4: Test SQL execution**

Inside the TUI:
1. Type `SELECT * FROM users;` in SQL input
2. Press Ctrl+Enter
3. Expected: result table shows id, name, email, created_at columns with 2 rows

- [ ] **Step 5: Test scrolling**

Make the result larger with:
```sql
INSERT INTO users (name, email) SELECT 'User' || n, 'user' || n || '@test.com' FROM generate_series(1,50) n;
SELECT * FROM users;
```
Then use arrow keys, PgUp/PgDn to verify scrolling.

---

## Spec Coverage Check

| Spec Requirement | Task(s) |
|---|---|
| CLI args for connection | Task 3 |
| DB connection (tokio-postgres) | Task 3 |
| Schema/table/column loading | Task 4 |
| Sidebar tree display | Task 8 |
| Multi-line SQL input | Task 6 |
| Ctrl+Enter execution | Task 10 |
| Result table display | Task 7 |
| Row scrolling (up/down) | Task 7 |
| Column scrolling (left/right) | Task 7 |
| Status bar (connection state, host, port, db) | Task 5 |
| Tab panel switching | Task 10 |
| Traditional shortcuts (arrows, PgUp/PgDn) | Task 10 |
| Error display in result area | Task 7 |


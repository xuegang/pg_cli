use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    Sidebar,
    Editor,
    Results,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: Option<String>,
    pub dbname: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaNode {
    pub name: String,
    pub tables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub is_nullable: bool,
    pub is_primary_key: bool,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionState {
    pub visible: bool,
    pub items: Vec<String>,
    pub selected: usize,
}

impl Default for CompletionState {
    fn default() -> Self {
        Self { visible: false, items: Vec::new(), selected: 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryPopup {
    pub visible: bool,
    pub items: Vec<String>,
    pub selected: usize,
    pub filter: String,
}

impl Default for HistoryPopup {
    fn default() -> Self {
        Self { visible: false, items: Vec::new(), selected: 0, filter: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorState {
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub scroll_offset: u16,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
    pub history_saved: String,
    pub completion: CompletionState,
    pub history_popup: HistoryPopup,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_line: 0,
            cursor_col: 0,
            scroll_offset: 0,
            history: Vec::new(),
            history_idx: None,
            history_saved: String::new(),
            completion: CompletionState::default(),
            history_popup: HistoryPopup::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnDef {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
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
            port: 0,
            db_name: String::new(),
            version: String::new(),
            error_message: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppState {
    pub active_panel: Panel,
    pub sidebar: SidebarState,
    pub editor: EditorState,
    pub results: ResultsState,
    pub status: StatusState,
    pub should_quit: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_panel: Panel::Editor,
            sidebar: SidebarState::default(),
            editor: EditorState::default(),
            results: ResultsState::default(),
            status: StatusState::default(),
            should_quit: false,
        }
    }
}

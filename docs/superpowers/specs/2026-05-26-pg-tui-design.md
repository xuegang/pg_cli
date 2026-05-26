# pg_tui — Rust TUI PostgreSQL 客户端设计文档

## 概述

pg_tui 是一个基于 Rust 和 ratatui 构建的终端 UI PostgreSQL 客户端，目标是在终端中提供比 psql 更友好的交互体验。

## 技术栈

| 组件 | 选择 | 说明 |
|---|---|---|
| TUI 框架 | ratatui | Rust 生态最成熟的 TUI 框架 |
| 终端后端 | crossterm | 跨平台终端控制，事件处理 |
| 异步运行时 | tokio | 异步事件循环 + 数据库查询 |
| 数据库驱动 | tokio-postgres | 异步 PostgreSQL 客户端 |
| CLI 解析 | clap | 命令行参数解析 |

## 架构

模块化 MVC 风格架构：

```
src/
├── main.rs              # 入口点：CLI 解析 → 连接 DB → 启动 TUI
├── app.rs               # App 状态机 + 主事件循环
├── db/
│   ├── mod.rs           # DbConn: 连接生命周期管理
│   └── query.rs         # QueryResult: SQL 执行与结果封装
├── ui/
│   ├── mod.rs           # 主布局编排 (Layout::default)
│   ├── sidebar.rs       # SchemaTree: Schema/表/列 树形控件
│   ├── sql_input.rs     # SqlInput: 多行 SQL 编辑器
│   ├── result_table.rs  # ResultTable: 带滚动的表格渲染
│   └── status_bar.rs    # StatusBar: 连接状态栏
└── types.rs             # 共享数据类型定义
```

## 布局

```
┌──────────────────────────────────────────────────┐
│ ┌──────────────┬───────────────────────────────┐ │
│ │              │  SQL Input (垂直 30%)          │ │
│ │  Sidebar     ├───────────────────────────────┤ │
│ │  (水平 25%)  │  Result Table (垂直 70%)       │ │
│ │              │  ← 水平 + 垂直滚动              │ │
│ └──────────────┴───────────────────────────────┘ │
│  Status Bar: ● Connected | localhost:5432 | mydb  │
└──────────────────────────────────────────────────┘
```

## 核心数据类型

```rust
/// 应用模式（当前聚焦面板）
enum AppMode {
    Sidebar,
    SqlInput,
    Result,
}

/// Schema 信息
struct SchemaInfo {
    name: String,
    tables: Vec<TableInfo>,
}

/// 表信息
struct TableInfo {
    name: String,
    columns: Vec<ColumnInfo>,
}

/// 列信息
struct ColumnInfo {
    name: String,
    data_type: String,
}

/// 查询结果
struct QueryResult {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    row_count: usize,
    duration: std::time::Duration,
}

/// 连接状态
enum ConnectionStatus {
    Connected,
    Disconnected,
    Error(String),
}

/// 应用总状态
struct AppState {
    mode: AppMode,
    connection: DbConnection,
    schemas: Vec<SchemaInfo>,
    sql_buffer: String,
    query_result: Option<QueryResult>,
    result_scroll: (u16, u16), // (row, col)
}
```

## 事件处理

| 按键 | 全局 | Sidebar | SqlInput | Result |
|---|---|---|---|---|
| Tab | 循环切换焦点 | — | — | — |
| ↑↓ | — | 树导航 | 光标移动 | 行滚动 |
| ←→ | — | 展开/收起 | 光标移动 | 列水平滚动 |
| PgUp/PgDn | — | — | — | 翻页 |
| Enter | — | 展开/收起节点 | 换行 | — |
| Ctrl+Enter | — | — | 执行 SQL | — |
| Esc | — | — | — | — |
| Ctrl+C | 退出程序 | — | — | — |
| Ctrl+U | — | — | 清行 | — |

事件循环流程：
1. 读取键盘事件
2. 全局按键优先处理 (Tab, Ctrl+C)
3. 根据 AppMode 分发给对应组件的 handler
4. 组件 handler 更新 AppState
5. 触发重渲染

## 数据库交互

### 连接流程
```
pg_tui --host localhost --port 5432 --user postgres --db mydb
  → clap 解析参数
  → tokio-postgres::connect()
  → 成功: 加载 information_schema → 进入 TUI
  → 失败: 打印错误 → exit(1)
```

### 查询流程
```
用户输入 SQL → Ctrl+Enter
  → App::execute_query() 被调用
  → 显示 "Running..." 状态
  → tokio::spawn(async { client.query(&sql).await })
  → 等待完成
  → 成功: 解析为 QueryResult → 更新 result_table
  → 失败: 结果区显示红色错误信息
```

### 侧边栏数据
```
连接后自动查询:
  SELECT table_schema, table_name, column_name, data_type
  FROM information_schema.columns
  WHERE table_schema NOT IN ('pg_catalog', 'information_schema')
  ORDER BY table_schema, table_name, ordinal_position;

→ 构建 Vec<SchemaInfo> 树形结构
```

## V0.1 实现范围

| 功能 | 包含 | 说明 |
|---|---|---|
| CLI 参数连接 | ✅ | host/port/user/db/sslmode 等 |
| 多行 SQL 输入 | ✅ | 基本文本编辑，Ctrl+Enter 执行 |
| SQL 执行 | ✅ | 异步查询，结果展示 |
| 结果表格 | ✅ | 自动列宽，行列滚动 |
| 侧边栏树 | ✅ | Schema→表→列 三级 |
| 状态栏 | ✅ | 连接状态/主机/库名 |
| 错误显示 | ✅ | 查询错误在结果区域红色显示 |
| 结果行数限制 | ✅ | 默认最多 1000 行防 OOM |
| Tab 面板切换 | ✅ | 三个面板循环切换 |
| 连接断开处理 | ❌ | 后续版本 |
| SQL 历史 | ❌ | 后续版本 |
| 多连接管理 | ❌ | 后续版本 |
| SQL 语法高亮 | ❌ | 后续版本 |
| 结果导出 | ❌ | 后续版本 |
| 表结构详情 | ❌ | 后续版本 |

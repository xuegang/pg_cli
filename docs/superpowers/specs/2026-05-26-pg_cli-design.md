# pg_cli: PostgreSQL TUI Client 设计文档

## 概述

基于 Rust + ratatui 开发的终端 PostgreSQL 客户端，替代 psql 的交互式操作体验。参考 pgAdmin 的能力子集，聚焦于日常查询和 schema 浏览的 TUI 化。

## 技术栈

| 依赖 | 用途 |
|------|------|
| `ratatui` (0.28+) | TUI 框架 |
| `crossterm` (0.28+) | 终端事件处理 |
| `tokio-postgres` (0.7+) | 异步 PostgreSQL 驱动 |
| `clap` (4.x) | 命令行参数解析 |
| `tokio` (1.x) | 异步运行时 |

## 命令行接口

支持两种参数格式：

```bash
pg_cli postgresql://user:pass@localhost:5432/mydb
pg_cli -h localhost -p 5432 -U user -d mydb
```

默认值：host=localhost, port=5432, user=$USER, dbname=$USER。密码可选，通过连接字符串传入。

## 系统架构

### 状态模型

```
AppState
├── active_panel: Panel          # Sidebar | Editor | Results
├── sidebar: SidebarState        # schema 树 + 展开状态 + 选中的表详情
├── editor: EditorState          # SQL 文本 + 光标位置
├── results: ResultsState        # 多标签结果集
├── status: StatusState          # 连接信息
└── db_client: Option<PgClient>  # 数据库连接
```

### 事件循环

1. 启动 → 解析命令行参数 → 连接 DB → 加载 schema 列表
2. 进入事件循环：`crossterm::event::poll()` → 匹配键盘事件 → 更新 AppState → 调用 `ratatui::render()`
3. SQL 执行：Ctrl+Enter → 异步查询 → 结果存入 results_state → 自动聚焦到结果区
4. Tab 切换焦点 → 更新 `active_panel` → render 时高亮当前面板边框

### 错误处理

- 连接失败 → 状态栏显示 `✗ Connection failed: <原因>`，TUI 仍保持打开
- SQL 执行出错 → 结果区用红色文本显示错误信息，替代表格
- 连接断开 → 状态栏显示 `✗ Disconnected`

## 布局

垂直分割：
- 主区域（剩余空间）：水平 30%/70% 分割
  - 左侧 30%：侧边栏
  - 右侧 70%：垂直 50%/50% 分割
    - 上方：SQL 编辑器
    - 下方：结果区（含标签栏）
- 状态栏（底部固定 1 行）

当前焦点面板用青色边框高亮，其他面板用灰色边框。

## 组件设计

### 侧边栏

连接成功后自动加载 schema 列表。`▶`/`▼` 切换展开/折叠，显示其下的表。选中表时加载字段详情（名称、类型、nullable、主键、默认值）。

数据结构：
```rust
SidebarState {
    schemas: Vec<SchemaNode>,         // 树形结构
    selected_schema: usize,
    selected_table: Option<(usize, usize)>,
    table_details: Option<Vec<ColumnInfo>>,
}
```

查询 SQL：使用 `information_schema.schemata` / `information_schema.tables` / `information_schema.columns` 联合查询获取层次数据和字段详情。

### SQL 编辑器

多行文本编辑器，行号显示，Ctrl+Enter 执行全部 SQL。

```rust
EditorState {
    lines: Vec<String>,     // 每行文本
    cursor_line: usize,
    cursor_col: usize,
    scroll_offset: u16,
}
```

### 结果区

多标签页（每次执行产生一个标签 + 查看表结构产生一个标签），表格展示，固定表头，支持行列滚动。

```rust
ResultTab {
    title: String,                  // 标签名
    columns: Vec<ColumnDef>,        // 列定义
    rows: Vec<Vec<String>>,         // 数据行
    scroll_x: u16,                  // 水平滚动偏移
    scroll_y: u16,                  // 垂直滚动偏移
    status_msg: String,             // "100 rows in 0.032s"
}

ResultsState {
    tabs: Vec<ResultTab>,
    active_tab: usize,
}
```

单元格内容过长时截断显示 `..`，列名过长同理。表结构详情以 `📋 tablename` 标签名展示在新标签中。

### 状态栏

固定底部 1 行，显示：
- 左侧：`● Connected`（绿色）或 `✗ Disconnected`（红色）
- 中间：`host:port | dbname`
- 右侧：PostgreSQL 版本号

## 键盘映射

| 快捷键 | 作用域 | 作用 |
|--------|--------|------|
| `Tab` / `Shift+Tab` | 全局 | 切换焦点面板 |
| `↑` `↓` | 侧边栏 | 导航 schema/表行 |
| `→` / `Enter` | 侧边栏 | 展开 schema / 选中表加载详情 |
| `←` | 侧边栏 | 折叠 schema |
| 字母/数字/符号 | 编辑器 | 输入文本 |
| `Enter` | 编辑器 | 换行 |
| `↑` `↓` `←` `→` | 编辑器 | 移动光标 |
| `Backspace` / `Delete` | 编辑器 | 删除字符 |
| `Ctrl+Enter` | 编辑器 | 执行 SQL |
| `↑` `↓` | 结果区 | 垂直滚动行 |
| `←` `→` | 结果区 | 水平滚动列 |
| `Ctrl+←` `Ctrl+→` | 结果区 | 切换标签页 |
| `q` | 全局 | 退出（需确认） |

## 第一期范围 (MVP)

- 命令行参数连接数据库
- sidecar schema/表树 + 选中查看表结构详情
- SQL 多行编辑器 + Ctrl+Enter 执行
- 结果表格展示 + 行列滚动 + 多标签页
- 底部状态栏
- 基本错误处理（连接失败、SQL 错误）

### 后续迭代

- SQL 语法高亮
- 导出 CSV/JSON
- 查询历史
- 自动补全
- 鼠标支持
- 编辑数据

## 项目结构

```
pg_cli/
├── Cargo.toml
└── src/
    ├── main.rs           # 入口 + 参数解析 + 事件循环
    ├── app.rs            # AppState 定义 + 初始化 + 更新
    ├── db.rs             # tokio-postgres 连接 + 查询封装
    ├── ui/
    │   ├── mod.rs        # render 入口
    │   ├── sidebar.rs    # 侧边栏渲染
    │   ├── editor.rs     # SQL 编辑器渲染
    │   ├── results.rs    # 结果表格 + 标签渲染
    │   └── status.rs     # 状态栏渲染
    ├── event.rs          # 键盘事件处理分发
    └── types.rs          # 公共类型定义
```

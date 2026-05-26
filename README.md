# pg_cli

一个用 Rust + [ratatui](https://github.com/ratatui/ratatui) 构建的 PostgreSQL TUI 客户端，旨在提供轻量、高效的终端数据库操作体验。

## 特性

- **三面板布局**：侧边栏（Schema/表树）| SQL 编辑器 | 结果表格
- **Schema 浏览**：显示数据库 Schema、表、字段详情（按 `E` 查看选中表）
- **SQL 编辑**：带行号、psql 风格提示符（`=#` / `-#`）、硬件光标
- **SQL 关键词自动补全**：输入时自动匹配，↑↓ 选择，Enter 补全
- **查询历史**：`Ctrl+P`/`Ctrl+N` 浏览，`F8` 打开历史弹窗（可过滤）
- **多结果标签**：多个查询结果以标签页形式显示，`Ctrl+←→` 切换，`Ctrl+W` 关闭
- **行列滚动**：支持大结果集水平/垂直滚动，带直观滚动条
- **状态栏**：显示连接信息、错误消息、当前状态

## 快捷键

| 按键 | 功能 |
|---|---|
| `Tab` | 切换面板焦点 |
| `F5` / `Ctrl+Enter` | 执行 SQL |
| `E` | 查看选中表详情 |
| `F8` | 打开历史弹窗 |
| `Ctrl+P` / `Ctrl+N` | 历史浏览 |
| `Ctrl+←` / `Ctrl+→` | 切换结果标签 |
| `Ctrl+W` | 关闭当前结果标签 |
| `Esc` | 关闭补全/历史弹窗 |
| `↑` / `↓` | 面板内导航 |
| `q` / `Ctrl+C` | 退出 |

## 安装

### 前置要求

- [Rust](https://www.rust-lang.org/) 1.70+
- 可用的 PostgreSQL 数据库

### 从源码编译

```bash
git clone https://github.com/YOUR_USERNAME/pg_cli.git
cd pg_cli
cargo build --release
./target/release/pg_cli postgresql://user:password@localhost:5432/mydb
```

## 使用

通过 PostgreSQL 连接 URI 连接数据库：

```bash
# 使用连接 URI
pg_cli postgresql://user:password@localhost:5432/mydb

# 或使用独立参数
pg_cli -H localhost -p 5432 -U user -d mydb
```

### 连接参数

| 参数 | 说明 |
|---|---|
| `postgresql://...` | 连接 URI |
| `-H` / `--host` | 数据库主机 |
| `-p` / `--port` | 端口号（默认 5432） |
| `-U` / `--user` | 用户名 |
| `-d` / `--dbname` | 数据库名 |
| `--password` | 密码（可选） |

## 技术栈

- **Rust** — 系统编程语言
- **ratatui** — TUI 渲染框架
- **crossterm** — 终端控制
- **tokio-postgres** — 异步 PostgreSQL 驱动
- **clap** — CLI 参数解析
- **tokio** — 异步运行时

## 项目结构

```
src/
├── main.rs      # 入口、事件循环
├── app.rs       # 应用状态管理
├── types.rs     # 核心类型定义
├── cli.rs       # CLI 参数解析
├── db.rs        # 数据库交互
├── event.rs     # 键盘事件处理
└── ui/
    ├── mod.rs   # 布局渲染入口
    ├── sidebar.rs  # 侧边栏
    ├── editor.rs   # SQL 编辑器
    ├── results.rs  # 结果表格
    └── status.rs   # 状态栏
```

## 许可

MIT

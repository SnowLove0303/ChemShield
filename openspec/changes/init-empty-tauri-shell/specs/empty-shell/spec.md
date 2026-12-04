# empty-shell Specification

## Purpose
定义 Phase 1 最小空白 Tauri v2 + Rust Windows `.exe` 底座的行为、空白界面边界与分层约束。

## ADDED Requirements

### Requirement: 空白 Tauri v2 + Rust 桌面可执行外壳
The application MUST build into a standalone Windows `.exe` binary using Tauri v2 and Rust, and MUST launch a native desktop window without external dev-server dependencies.

#### Scenario: Release 可执行文件独立编译与启动
- **WHEN** 在项目目录执行 Tauri/Rust Release 构建
- **THEN** 生成可独立运行的 Windows `.exe` 文件，启动后渲染空白窗口且无崩溃或错误退出。

### Requirement: 零功能与零说明性文本界面边界
The rendered desktop window MUST contain zero business features, zero interactive controls, and zero explanatory or placeholder text.

#### Scenario: 窗口正文纯空白渲染
- **WHEN** 打开已编译的 `.exe` 窗口并检查内嵌前端承载页源码
- **THEN** 窗口正文仅呈现空白画布，DOM 中不包含任何按钮、表单、示例数据或说明性文本节点。

### Requirement: L0-L4 架构边界预留
The repository MUST establish L0 governance (`AGENTS.md`, `openspec/`) and reserve orthogonal L1-L4 boundaries without embedding any business literals or regulatory rules inside L2 core.

#### Scenario: 目录与治理规范就绪
- **WHEN** 检视项目根目录与源码结构
- **THEN** 存在完整 `AGENTS.md`（含 L0–L4 与 Class A–D 红线）及干净的 Tauri 宿主入口，无业务硬编码。

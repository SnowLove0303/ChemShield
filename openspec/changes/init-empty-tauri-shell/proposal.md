# Change: 初始化空白 Tauri v2 + Rust Windows 桌面底座 (.exe)

## Why
按照用户裁定（先构建无任何业务功能与说明性文本的空白 `.exe` 底座框架，再逐步扩展具体业务功能），首先在项目根目录建立符合 L0–L4 分层与 Class A–D 规范的最小可运行 Tauri v2 + Rust 桌面空白外壳，作为后续所有能力演进的工程基线。

## What Changes
- **补齐项目级 L0 治理基线**：建立项目根目录 `AGENTS.md` 与 `openspec/` 规格目录。
- **搭建 L4 最小 Tauri v2 + Rust 空白桌面底座**：
  - `src-tauri/`：Tauri v2 Rust 宿主工程与 `windows` 窗口配置（无默认示例文案、无业务命令）。
  - `frontend/index.html`：纯空白静态承载页（0 业务功能、0 说明性文本、0 交互按钮）。
  - 预留 `L1/L2/L3` 物理分层目录占位（`schemas/`、`core/`、`domain/`、`acl/`）以维持架构边界（当前保持空结构，不引入业务功能）。
- **构建产物验证**：编译生成独立可双击运行的 Release Windows `.exe`。

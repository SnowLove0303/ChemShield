# Change: 搭建极简可折叠左侧竖向导航栏外壳

## Why
完成空白 `.exe` 外壳与 SQLite + RoHS 标杆底座后，按开发节奏进入 L4 桌面交互界面建设第一阶段：先落地左侧竖向主导航栏与状态切换框架，为后续接入各业务视图提供稳定外壳，同时保持内容画布纯空白、零废话。

## What Changes
- **前端工程基座升级（L4）**：在根目录建立 `Vite + React + TypeScript` 工程（`src/` -> `dist/`），并在 `src-tauri/tauri.conf.json` 接入 `beforeBuildCommand` 与 `frontendDist: "../dist"`。
- **实现极简左侧竖向导航栏**：
  - 4 个核心一级入口：`合规筛查`、`项目记录`、`法规库`、`系统设置`（支持顶部/底部分区与一键展开/收起）；
  - 完整定义 Default / Hover / Focus-Visible / Active / Disabled 五态与全键盘 Tab/Enter/Space 切换；
  - 右侧主工作区在各模块接入前保持完全空白画布（仅切换激活路由状态，零说明文本与废话卡片）。

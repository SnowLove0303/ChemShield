# Change: 将导航重构为「一级合规筛查 + 二级三子功能」两级架构

## Why
根据最新产品信息架构裁定，收拢左侧一级主导航仅保留 `合规筛查` 单一核心域，并将 `CAS输入与核查报告`、`项目记录`、`法规库` 三项高频工作流下沉为 `合规筛查` 顶部横向二级导航栏，使桌面端层次更聚焦且左侧栏收起时二级导航仍保持清晰可达。

## What Changes
- **重构导航配置模型（`src/config/navigation.ts`）**：一级导航仅保留 `合规筛查`；为一级项配置通用 `subItems` 数组，声明 `CAS输入与核查报告`、`项目记录`、`法规库` 三个二级子项。
- **新增顶部横向二级导航组件（`src/components/SubNavBar.tsx` + `src/styles/tokens.css`）**：实现默认/悬停/键盘聚焦/激活/禁用五态，底部 2px 品牌指示条标示当前激活子视图。
- **更新主容器（`src/App.tsx`）**：联动一级与二级路由状态，保持下方 `<main>` 工作区纯空白画布（零说明文本）。
- **重编与同步产出**：重新执行 `pnpm tauri build --no-bundle` 并同步更新 `output/universal-compliance-shell.exe`。

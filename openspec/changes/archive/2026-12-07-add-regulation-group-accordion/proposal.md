# Change: Add Collapsible Substance Group Accordion and View Mode Switch to Regulation Detail Page

## Why
当前第二页「完整管控清单」直接以百余行纯平铺长表展示所有受控条目（例如 RoHS 有 `111` 条分属 `10` 个管控大类），用户浏览时需要先滚动较长列表才能看清法规整体包含哪些大类以及每类的条目规模。为兼顾大类总览与精确查表，在第二页新增基于受控组别的折叠/展开功能、全局展开/收起控制与分组/平铺视图切换。

## What Changes
- **纯粹分组渲染原语（`src/components/RegulationDetailView.tsx`）**：
  - 将后端 `get_regulation_detail` 返回的 `rules` 按 `group_code` / `group_name_zh` 动态聚合成有序分组（无 `group_code` 的独立条目自动归入通用兜底组 `独立管控条目`），不修改任何后端 Rust / SQLite 代码。
  - 默认采用**分组视图 + 全部折叠**，每个组头横条展示组别序号、组别名称、组内一致限值摘要（存在多种限值时显示摘要提示）及条数（`N 条`），点击组头或按键盘 `Enter` / `Space` 可独立展开或折叠明细；展开态下组内表格省去冗余「管控组别」列以放宽 CAS 号、物质名称与豁免说明列宽。
  - 筛选工具栏新增 **`分组 / 平铺`** 视图切换与 **`全部展开 / 全部收起`** 控制；当用户输入关键词、选择组别或管控模式过滤时，命中结果的组别自动展开，清空筛选后恢复折叠受控态。
- **样式适配（`src/styles/tokens.css`）**：新增组别折叠面板（`.reg-group-list`、`.reg-group-card`、`.reg-group-trigger`）、五态交互及响应式布局样式。

## Impact
- Affected specs: `regulation-library`
- Affected code: `src/components/RegulationDetailView.tsx`、`src/styles/tokens.css`（纯 L4 UI 展示层，Rust 后端与 L1/L2/L3 `git diff == 0`）

# Change: 更新中心弹窗极致少字精简与默认折叠设置，并发布 v1.0.3

## Why
用户在实测截图后反馈更新中心弹窗中仍然存在过多非必要说明文字与更新项细节（发行说明段落 `notes`、UTC 秒级时间戳、默认直接展开的镜像设置块、长提示语等），不够精简。需要按高克制少字设计，默认只呈现「法规库」与「客户端」两行核心状态与操作，将「更新设置」折叠收起，并同步升版为 `v1.0.3`。

## What Changes
- **更新中心极简少字重构 (`src/components/UpdateCenterModal.tsx`, `src/App.tsx`, `src/styles/tokens.css`)**：
  - 弹窗标题精简为 `更新中心`（右侧紧凑显示 `v1.0.x`）；
  - 默认仅显示两张单行紧凑卡片：`法规库`（`{count} 部` + `已是最新` / `同步更新 (N)`，待更新时仅列简洁短名，去掉规则条数与 `CAS 中文词典` 附注，去掉 `上次同步 YYYY-MM-DD HH:MM:SS UTC`）与 `客户端`（`v1.0.x` + `已是最新` / `更新并重启` / `前往下载`，**彻底移除 `upd-notes` 发行说明段落**）；
  - 底部设置区默认折叠为单个文本切换按钮 `更新设置`（带小箭头图标，`aria-expanded` 可达），点击后方才展开 `启动时自动检查` 开关与 `自定义源` 单行输入；
  - 精简提示语：`已同步最新法规与词典`、`已保存`。
- **发版上线 `v1.0.3`**：
  - 更新 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json` 版本为 `1.0.3`，运行全量测试、UI-Slop 校验、签名 `pnpm tauri build` 并发布 GitHub Release `v1.0.3`。

## Impact
- **拟变清单**：`src/components/UpdateCenterModal.tsx`、`src/App.tsx`、`src/styles/tokens.css`、`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`output/`、`openspec/specs/navigation-shell/spec.md`。
- **Zero-Touch 保持现状清单**：`src-tauri/src/`（Rust L2 引擎、同步校验与数据库层 0 改动）、`schemas/`（5 部法规、53,254 行词库与 `manifest.json` 0 改动）、`src/components/{CasCheckView,ComplianceReportView,RegulationLibraryView,RegulationDetailView,SidebarNav,SubNavBar}.tsx`（0 改动）。

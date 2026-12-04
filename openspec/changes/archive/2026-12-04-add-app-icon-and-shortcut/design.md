# Design: 应用图标升级与桌面快捷方式构建

## 1. 架构分层定位（L0–L4）
- **L4 桌面包装与分发资产（`src-tauri/icons/`、`src-tauri/tauri.conf.json`、Desktop `.lnk`）**：纯视觉品牌与系统快捷入口配置，不触碰 `src/` 页面逻辑与 Rust `core/`/`domain/`/`infra/` 任何代码。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives**：复用 Tauri v2 CLI 内置 `tauri icon` 图像多尺寸转码原语与 Windows `WScript.Shell` COM 快捷方式创建机制。
- **Pluggable Schema / Assets**：母版图标置于 `src-tauri/icons/app-icon-master.png`，派生图标集由 CLI 确定性生成。
- **Class 归属**：纯 L4 静态品牌资产替换，零 L2/L3 源码改动。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：`tauri.conf.json` 通过标准图标路径数组引用打包资产，与具体图标图形完全解耦。
2. **不可外部化理由**：Windows PE 资源图标与 `.exe` 窗口图标在编译期由 `tauri-build` / `tauri-winres` 静态嵌入二进制。
3. **通用不变量声明**：必须提供有效 RGBA PNG 与多尺寸 `.ico`（含 16–256px），不得包含损坏图像或硬编码桌面绝对路径进应用源码。
4. **>= 2 正交场景验证**：
   - **正例**：生成母版 PNG → `pnpm tauri icon` 生成全套尺寸 → `tauri build --no-bundle` 编译出带新图标的 `.exe` → 桌面 `.lnk` 准确指向 `output/universal-compliance-shell.exe`。
   - **异构例**：后续替换任何新母版 PNG 并重新执行 `pnpm tauri icon` + 构建即可无缝换标，零源码改动。
   - **边界/反例**：若目标 `.exe` 不存在或 `.lnk` `TargetPath` 指向错误路径，校验步骤直接报错拦截。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L4 Assets]` `src-tauri/icons/*`、`src-tauri/tauri.conf.json`、`output/universal-compliance-shell.exe`
  - `[Desktop Shortcut]` `%USERPROFILE%\Desktop\水性材料法规工具.lnk`
- **保持现状承诺清单**：
  - `src/` 前端代码、`src-tauri/src/` 全部 Rust 模块、`schemas/`、`docs/` 保持不变。

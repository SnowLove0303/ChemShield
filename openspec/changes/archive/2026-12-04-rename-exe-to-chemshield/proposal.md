# Change: Rename Desktop Deliverable Executable to ChemShield.exe

## Why
当前应用窗口标题、桌面快捷方式（`ChemShield.lnk`）与侧栏精密切角文字标均已统一为 `ChemShield`，但编译产出的桌面端可执行文件名仍沿用开发期占位名 `universal-compliance-shell.exe`。应用户需求，将产物可执行文件名称统一为 `ChemShield.exe`，同步切换桌面快捷方式目标路径与图标引用，并清理旧占位 `.exe`，同时保持内部 Crate 库名、`identifier`、数据库 `compliance.db` 及前端界面零破坏性变化。

## What Changes
- 在 `src-tauri/tauri.conf.json` 将 `productName` 设为 `ChemShield`（保留 `identifier: "com.universal.compliance.shell"` 与窗口设置不变）。
- 在 `src-tauri/Cargo.toml` 通过 `[[bin]]` 目标声明主桌面程序二进制名称为 `ChemShield`（`path = "src/main.rs"`）并更新 `default-run = "ChemShield"`，保持 `[package].name`、`[lib].name`（`universal_compliance_shell_lib`）与 `import_packs` 二进制工具兼容性不变。
- 更新交付目录为 `output/ChemShield.exe`，移除遗留 `output/universal-compliance-shell.exe`（先自动结束旧进程），并更新桌面快捷方式 `ChemShield.lnk` 的 `TargetPath` 与 `IconLocation` 至 `output/ChemShield.exe`。
- 更新 `openspec/specs/app-branding/spec.md` 中关于 `.exe` 命名与桌面快捷方式指向目标的规格条款。

## Impact
- Affected specs: `app-branding`
- Affected code/config: `src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`（仅构建与壳层元数据，L2 Core / L3 ACL / 前端源码零改动）

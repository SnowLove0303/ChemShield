# app-branding Specification

## Purpose
定义桌面应用多分辨率图标资产生成、Release `.exe` 图标内嵌以及 Windows 桌面快捷方式创建标准。

## Requirements

### Requirement: 高清多分辨率桌面图标内嵌
The application MUST bundle a complete multi-resolution icon set (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`, `icon.png`) generated from a verified master artwork into the compiled Windows executable `ChemShield.exe`.

#### Scenario: 多分辨率图标生成与 Release 重编通过
- **WHEN** 基于母版图标执行 `pnpm tauri icon` 并运行 `pnpm tauri build --no-bundle`
- **THEN** `src-tauri/icons/` 包含完整多分辨率 `.png` 与 `.ico` 资产，且 Release 产物 `src-tauri/target/release/ChemShield.exe` 编译成功无报错。

### Requirement: Windows 桌面快捷方式创建
The project MUST provide a Windows `.lnk` shortcut named `ChemShield.lnk` on the user's Windows Desktop pointing to `output/ChemShield.exe` with valid target path, working directory, and icon reference, and MUST remove stale `output/universal-compliance-shell.exe` artifacts so only `ChemShield.exe` is exposed for delivery.

#### Scenario: 桌面快捷方式属性完整有效
- **WHEN** 检查桌面快捷方式 `ChemShield.lnk` 的 COM 属性与 `output/` 目录内容
- **THEN** `TargetPath` 精确指向 `F:\项目\通用级法律法规系统\output\ChemShield.exe`、`IconLocation` 指向 `F:\项目\通用级法律法规系统\output\ChemShield.exe,0`、`WorkingDirectory` 指向 `F:\项目\通用级法律法规系统\output`、目标文件存在，且 `output/` 不再残留旧名 `universal-compliance-shell.exe`。

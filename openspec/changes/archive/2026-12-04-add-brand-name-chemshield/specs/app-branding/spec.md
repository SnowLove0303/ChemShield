# app-branding Specification Delta

## MODIFIED Requirements

### Requirement: Windows 桌面快捷方式创建
The project MUST provide a Windows `.lnk` shortcut named `ChemShield.lnk` on the user's Windows Desktop pointing to `output/universal-compliance-shell.exe` with valid target path, working directory, and icon reference.

#### Scenario: 桌面快捷方式属性完整有效
- **WHEN** 检查桌面快捷方式 `ChemShield.lnk` 的 COM 属性
- **THEN** `TargetPath` 精确指向 `F:\项目\通用级法律法规系统\output\universal-compliance-shell.exe`、`WorkingDirectory` 指向 `F:\项目\通用级法律法规系统\output`、且目标文件存在。

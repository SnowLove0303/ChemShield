# Change: 升级应用高清多分辨率图标并构建 Windows 桌面快捷方式

## Why
替换初始占位单色方块图标，为桌面 `.exe` 注入符合水性材料合规工具定位的极简工业风多分辨率图标，并在 Windows 桌面创建直达快捷方式，提升日常研发启动辨识度与便利性。

## What Changes
- **生成并接入多分辨率图标资产**：生成高清母版图标并使用 Tauri CLI `tauri icon` 生成标准多尺寸 `.ico` / `.png` 图标集，更新 `src-tauri/tauri.conf.json` 图标列表并重新编译 Release `.exe`。
- **创建 Windows 桌面快捷方式**：在 Windows 桌面创建 `水性材料法规工具.lnk` 快捷方式，指向 `output/universal-compliance-shell.exe`（工作目录设为 `output/`，图标关联同目标 `.exe` 内嵌图标）。

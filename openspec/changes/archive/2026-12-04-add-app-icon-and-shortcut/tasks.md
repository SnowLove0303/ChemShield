## 1. 应用图标与桌面快捷方式
- [x] 1.1 生成极简工业风高清母版图标，视觉检查通过后落地至 `src-tauri/icons/app-icon-master.png`。
- [x] 1.2 运行 `pnpm tauri icon` 生成多分辨率 `.ico`/`.png` 资产并更新 `src-tauri/tauri.conf.json`。
- [x] 1.3 重新编译 Release `.exe`（`pnpm tauri build --no-bundle`）并同步至 `output/universal-compliance-shell.exe`。
- [x] 1.4 在 Windows 桌面创建 `水性材料法规工具.lnk` 快捷方式并校验其属性、跑通 `openspec validate --all --strict` 并归档。

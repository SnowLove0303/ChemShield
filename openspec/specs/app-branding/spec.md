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

### Requirement: ChemShield 1.0.0 正式版本清单、中文 README 与 GitHub Release 发行规范
The repository MUST standardize its release version to `1.0.0` across `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, provide a comprehensive Simplified-Chinese-first `README.md` accurately reflecting the 4 bundled L1 regulations (`CN_ROHS`, `EU_ROHS`, `EU_REACH_SVHC`, `BSBL`) and 51,541-entry CAS catalog, keep compiled binary/build directories excluded from Git history, publish the full repository history on branch `main` and tag `v1.0.0` to `https://github.com/SnowLove0303/ChemShield`, and attach a self-contained portable Windows x64 archive (`ChemShield-v1.0.0-win-x64.zip`) containing `ChemShield.exe`, pre-built `compliance.db` & `cas_catalog.db`, and `schemas/` to GitHub Release `v1.0.0`.

#### Scenario: 1.0.0 源码推送与 Release 发行包完整性校验
- **WHEN** 检查本地清单版本、远端 `SnowLove0303/ChemShield` `main` 分支与 `v1.0.0` Release 页面
- **THEN** 工程版本全量对齐 `1.0.0`，`README.md` 展示清晰准确，远端 `main` 包含全部源码、L1 规则/词库及 OpenSpec 记录，且 `v1.0.0` Release 附件可下载完整的便携绿色运行包。

### Requirement: Windows 标准 NSIS 安装器、用户数据目录隔离与签名自动升级
The application MUST bundle a Windows x64 NSIS installer with `createUpdaterArtifacts` enabled alongside the existing portable build, MUST configure `tauri-plugin-updater` and `tauri-plugin-process` with Ed25519 public-key verification and non-intrusive update center UI controls, MUST isolate user-writable SQLite databases (`compliance.db`, `cas_catalog.db`, and `sync_state.json`) under `app_local_data_dir` in installed mode while preserving sibling-directory operation in writable portable mode, and MUST provide a tag-triggered GitHub Actions release workflow building both the NSIS updater package and portable archive.

#### Scenario: 安装版升级与用户数据无损保留
- **WHEN** 运行基于 NSIS 构建的 `ChemShield` 客户端执行检查更新或安装程序升级
- **THEN** 程序二进制从安装目录平滑升级且不覆盖 `%LocalAppData%` 下的用户 `compliance.db`/`cas_catalog.db`/`sync_state.json`，绿色便携版依然兼容同目录离线运行。

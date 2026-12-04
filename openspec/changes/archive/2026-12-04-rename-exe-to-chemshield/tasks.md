## 1. 可执行文件改名为 ChemShield.exe 与交付同步
- [x] 1.1 更新 `src-tauri/tauri.conf.json`（`productName: "ChemShield"`）与 `src-tauri/Cargo.toml`（新增 `[[bin]] name = "ChemShield"` 与 `default-run = "ChemShield"`，保持库名与 `identifier` 不变）。
- [x] 1.2 运行 `pnpm tauri build --no-bundle`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`，确认产出 `src-tauri/target/release/ChemShield.exe` 且全测试通过。
- [x] 1.3 自动关闭可能运行中的旧/新名称进程，交付 `output/ChemShield.exe`、移除 `output/universal-compliance-shell.exe`、更新桌面 `ChemShield.lnk` 的 `TargetPath` 与 `IconLocation`，并校验 `compliance.db` 完好及前端门禁通过。
- [x] 1.4 归档 OpenSpec（`rename-exe-to-chemshield`）、校验 `--strict` 全通过并提交 Git。

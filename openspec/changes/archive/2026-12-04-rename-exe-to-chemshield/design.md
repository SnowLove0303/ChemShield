## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：本次仅调整 L1/L4 壳层构建配置（`tauri.conf.json` 产品名与 `Cargo.toml` `[[bin]]` 输出目标名）及环境交付脚本操作，不触碰 L2 Core（`core/cas.rs`）、L3 ACL（`domain/regulation_pack.rs`）、L1 SQLite Schema/Data 或任何前端 TSX/CSS。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：采用 Cargo 标准 `[[bin]]` 目标名映射与 Tauri `productName` 元数据配置分离「内部 Rust Crate/库接口名 (`universal_compliance_shell_lib`)」与「外部品牌发行可执行文件名 (`ChemShield.exe`)」，避免耦合重构内部模块与外部测试接口。
  2. **不可外部化理由**：Windows 编译产物文件名（`.exe`）及清单嵌入元信息由编译器与打包器在构建配置层面静态决定，必须通过 `Cargo.toml` 与 `tauri.conf.json` 配置生效。
  3. **通用不变量声明**：保持 `[lib].name = "universal_compliance_shell_lib"` 与 `identifier = "com.universal.compliance.shell"` 稳定不变，仅将桌面壳主入口 `src/main.rs` 绑定至品牌化二进制目标名，使内部辅助二进制（如 `src/bin/import_packs.rs`）、集成测试与现有用户数据目录完全正交兼容。
  4. **正交场景验证（≥ 2）**：
     - **正例（桌面壳主程序构建与交付）**：运行 `pnpm tauri build --no-bundle` 后生成 `src-tauri/target/release/ChemShield.exe`，复制到 `output/ChemShield.exe` 并更新 `ChemShield.lnk`（`TargetPath` + `IconLocation`）与清理 `output/universal-compliance-shell.exe`。
     - **异构正例（辅助 CLI 与既有集成测试）**：`src/bin/import_packs.rs` 与 `tests/db_schema_tests.rs`、`tests/regulation_pack_tests.rs` 继续通过 `universal_compliance_shell_lib` 编译与运行，全部 `9` 项测试零改动通过。
     - **边界/反例（旧进程锁定或数据连续性）**：同步前检查并自动结束残留 `universal-compliance-shell` / `ChemShield` 进程；`output/compliance.db` 与 `identifier` 保持不变，零数据迁移损耗。

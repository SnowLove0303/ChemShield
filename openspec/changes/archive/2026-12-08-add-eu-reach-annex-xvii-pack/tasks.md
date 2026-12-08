## 1. L2 / L3 通用合规引擎精确判定修复（Class D）
- [x] 1.1 修改 `src-tauri/src/core/report.rs`：在 `evaluate_single_rule` 的 `(Some(bounds), None)` 分支处理 `is_conditional`（返回 `CheckOutcome::ReviewRequired` `"限用条件"`）；为 `ReportRuleSpec` 增加可选字段 `#[serde(default)] pub group_kind: Option<String>` 并限定 `group_hits` 跨 CAS 加和仅对 `rule_mode == "GROUP_SUM"` 或 `group_kind == Some("ELEMENT")` 生效，其余分类组走单物质判定及同 CAS 重复行累加 `duplicate_cas_hits`
- [x] 1.2 修改 `src-tauri/src/lib.rs`：从 `detail.groups` 映射注入 `group_kind` 到 `ReportRuleSpec`，并在 `report.rs` 内联单元测试补充上述两种边界的双向验证断言

## 2. EU REACH Annex XVII (2026) L1 法规数据包与词库构建（Swarm reg-packer）
- [x] 2.1 基于已审计底稿 `docs/annex_xvii_research.json` 生成 `schemas/regulations/eu_reach_annex_xvii.json`，并通过 `schemas/regulation-pack.schema.json` 全量校验（0 非法 CAS、0 未知组别、0 `duplicate rule key`、0 伪造 CAS / `METRIC:`，完整 9 字段 `profile`、2024–2026 最新修订说明与法定 `GROUP_SUM`/`ELEMENT`/`GROUP` 拆分）
- [x] 2.2 将 `EU_REACH_ANNEX_XVII` 全部新增合法 CAS 的非空简体中文/英文名称无损追加至 `schemas/catalogs/iecsc_cas_catalog.tsv` 并幂等更新 `output/cas_catalog.db`（零覆盖现有 `IECSC` / `MANUAL`）
- [x] 2.3 运行 `python scripts/generate_manifest.py` 更新 `schemas/manifest.json` 索引与 SHA-256 摘要，并执行 `--check` 校验

## 3. 入库同步、集成测试与全链路核销
- [x] 3.1 使用 `import_packs` 将 `schemas/regulations/eu_reach_annex_xvii.json` 幂等导入 `output/compliance.db`，并同步更新 `output/schemas/`（与 `schemas/` 完全一致）
- [x] 3.2 在 `src-tauri/tests/regulation_pack_tests.rs` 新增 `EU_REACH_ANNEX_XVII` 独立集成测试，覆盖全条款幂等入库、`Entry 51` 邻苯 `GROUP_SUM` 加和超标、`Entry 77/27` 无质量限值 `CONDITIONAL` 返回 `ReviewRequired`、`Entry 71/74/80/81` 水性高关注溶剂/异氰酸酯、`Entry 72` 非加和分类不跨物质误报错以及中文词库解析；运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 3.3 完成 `openspec archive`、`openspec validate --all --strict`、Git 提交并推送远端以供在线分发更新验证

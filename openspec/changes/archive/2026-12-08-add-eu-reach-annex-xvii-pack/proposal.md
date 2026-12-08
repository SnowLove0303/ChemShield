# Change: 接入欧盟 REACH 附录 XVII 全量最新（2026 版 Entry 01–83）L1 法规数据包并修正条件无质量限值与非加和分组判定

## Why
1. **法规覆盖需求**：用户主要从事水性材料行业（涂料、树脂、胶粘剂、助剂等），此前系统已接入 `EU_ROHS`、`CN_ROHS`、`EU_REACH_SVHC` 与 `BSBL`，但缺少直接决定产品能否在欧盟生产、投放市场及下游制品合规的硬性法律门槛——**欧盟 REACH 法规附件 XVII（`EC 1907/2006 Annex XVII`，截至 2026 年最新修订文本 Entry 01–83）**。
2. **最全最权威口径与 CAS 直接核查（Gate 1 裁定）**：必须不限于本地旧 CSV 残缺底稿，按 2026 年 ECHA / EUR-Lex 最新有效全貌整合（含 2024–2026 新增与收紧修订，如 `(EU) 2024/1328` D4/D5/D6、`(EU) 2024/2462` PFHxA Entry 79、`(EU) 2025/660` PAH、`(EU) 2025/1090` DMAC/NEP Entries 80–81、`(EU) 2025/1731` CMR 增补、`(EU) 2025/1988` PFAS 消防泡沫 Entry 82、`(EU) 2026/859`/`1168`/`2501`/`2530`/`2593` 等），展开全部适用条款下的法定与族系明确 CAS，并使每条合法 CAS 具备简体中文与英文名称。
3. **L2 通用引擎契约审计发现的两处跨法规缺陷（Class D）**：在审阅 `docs/annex_xvii_research.json` 与 `src-tauri/src/core/report.rs` 时，确认存在两项不依赖具体法规实例的通用引擎逻辑缺陷：
   - 当规则 `rule_mode = "CONDITIONAL"` 且 `limit_value = None`（非质量分数限值，如迁移释放量、空气仓甲醛/氨气释放浓度或特定工艺禁限条件）且实测浓度 `> 0 ppm` 时，`evaluate_single_rule` 未区分 `is_conditional`，错误落入 `0.0 ppm` 黑名单禁用判定并返回红色 `FAIL`（与同文件 `format_rule_limit` 返回 `"条件限制"` 及 `bounds == 0`/`None` 返回 `ReviewRequired` 自相矛盾）；
   - `evaluate_compliance_report` 无条件对所有带 `group_code` 的规则触发跨 CAS `group_hits` 加和并与组内最小 `limit_value` 比较，导致纯分类展示用的 `kind = "GROUP"` 多限值分组（如 `Entry 72` 含 `1 ppm` 至 `3000 ppm`、`Entry 28` 致癌物或 `BSBL` 醛类/胺类、`EU_REACH_SVHC`）将互不相干的多个 CAS 错误加总触发全报告 `FAIL`。

## What Changes
- **L2 / L3 通用合规判定精度修正（Class D，零业务字面量）**：
  - `src-tauri/src/core/report.rs`：
    1. 在 `(Some(bounds), None)` 分支增加 `else if is_conditional` 判定，统一返回 `CheckOutcome::ReviewRequired`（`"条件受限（实测 ... / 无单一质量限值），需核实适用条件"`），保留 `BLACKLIST` + `limit_value: None` 的零容忍禁用语义（仍判 `Fail`）；
    2. 为 `ReportRuleSpec` 增加向后兼容可选字段 `#[serde(default)] pub group_kind: Option<String>`，仅对 `rule.rule_mode == "GROUP_SUM" || rule.group_kind.as_deref() == Some("ELEMENT")` 触发跨 CAS 同组加和 `group_hits`，其余分类组保留按单物质评估及同 CAS 多行重复输入累加（`duplicate_cas_hits`）。
  - `src-tauri/src/lib.rs`：在组装 `ReportRegulationSpec` 时从既有 `detail.groups` 映射注入 `group_kind`（零新增 SQL 查询）。
- **L1 权威法规数据包 (`schemas/regulations/eu_reach_annex_xvii.json`)**：
  - 基于已审计的 `docs/annex_xvii_research.json`，构建 `code = "EU_REACH_ANNEX_XVII"`、`country_region = "EU"`、`industry = "通用,涂料油墨,胶粘剂,高分子材料,纺织皮革,电子电器"` 的标准数据包，完整覆盖 Entry 01–83（现行 79 项，排除 7 项已废止条款），并将 11 项无单一 CAS 通则/结构族边界准确写入 9 字段 `profile`（零伪造 CAS，零 `METRIC:` 占位符）；
  - 按法定控制口径拆清分组（法定族加和项设 `GROUP_SUM`；单元素总量项 `Entry 23`/`47`/`63` 设 `kind = "ELEMENT"`；分类管理项设 `kind = "GROUP"`），保留同 CAS 多条款多情景规则并通过 `scope` 明确标注条款与适用口径（零 `duplicate rule key`）；
  - 消除研究底稿对 `Entry 16/17/18/19/27/41/58/65/77` 的 `limit_value = null + CONDITIONAL` 误判（经上述 L2 修复后稳定输出 `限用条件`）。
- **L1 离线词库、在线更新索引、SQLite 与验证闭环**：
  - 无损追加 `EU_REACH_ANNEX_XVII` 全部缺失合法 CAS 的简体中文与英文名称至 `schemas/catalogs/iecsc_cas_catalog.tsv` 并更新 `output/cas_catalog.db`（零覆盖现有 `IECSC` / `MANUAL`）；
  - 重新生成并校验 `schemas/manifest.json`（在线热更新清单索引）；
  - 导入 `schemas/regulations/eu_reach_annex_xvii.json` 至 `output/compliance.db`，同步 `output/schemas/`，并在 `src-tauri/tests/regulation_pack_tests.rs` 及 `src-tauri/src/core/report.rs` 增加单元与集成回归测试。

## Impact
- **受影响文件（拟变清单）**：
  - L2/L3 核心源码（严格限 2 个通用文件）：`src-tauri/src/core/report.rs`、`src-tauri/src/lib.rs`
  - L1 法规与词库/索引资产：`schemas/regulations/eu_reach_annex_xvii.json`（新增）、`schemas/catalogs/iecsc_cas_catalog.tsv`（增量追加 1,768 条）、`schemas/manifest.json`（刷新索引与 SHA-256）
  - 运行期数据库与发行输出：`output/compliance.db`、`output/cas_catalog.db`、`output/schemas/`
  - 自动化测试：`src-tauri/tests/regulation_pack_tests.rs`（新增集成测试，不修改现有 4 项测试断言）、`src-tauri/src/core/report.rs`（内联单元测试）
  - 规格文件：`openspec/specs/regulation-pack-standard/spec.md`、`openspec/specs/compliance-report/spec.md`
- **Zero-Touch 保持现状清单**：
  - 前端 UI 与服务层 `src/`（全部 `.ts`/`.tsx`/`.css` 文件）、`src-tauri/src/core/cas.rs`、`src-tauri/src/domain/`、`src-tauri/src/infra/`、`schemas/regulation-pack.schema.json`、`schemas/regulations/{eu_rohs,cn_rohs,eu_reach_svhc,bsbl}.json`、`schemas/update-sources.json`、`.github/`、SQLite 5 表结构均**保持完全零改动**。

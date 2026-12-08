# Design: EU REACH Annex XVII (2026) 全量 L1 数据包架构与 L2 条件/分组判定精化

## 1. 背景审计与实测事实依据
对 `docs/annex_xvii_research.json` 执行只读机械审计结果如下：
- **条款覆盖**：覆盖 `Entry 01`–`83` 全部现行 **79 项**条款（含 `18a`、`46a`、`50a`；已剔除 7 项废止条款 `22, 33, 39, 42, 44, 53, 67`；含 2024–2026 全部关键修订）。
- **CAS 与规则规模**：原始研究底稿展开 **3,755 条**条款级规则，覆盖 **2,892 个**去重有效 CAS 号，CAS 格式与校验位失败数 = **0**；全部 2,892 个 CAS 均已有非空简体中文名与英文名（空缺 0）；其中 1,768 个 CAS 尚未录入 `schemas/catalogs/iecsc_cas_catalog.tsv`（现有 51,486 行）。
- **无单一 CAS 条目（11 项）**：`03` (CLP 危险液体通则)、`18` (开放汞类)、`25` (Ugilec 121/21 无官方 CAS)、`40` (易燃娱乐气雾剂)、`47` (开放六价铬)、`68` (C9–C14 PFCA 结构通式)、`75` (CLP/化妆品交叉引用)、`78` (合成聚合物微粒形态)、`79` (PFHxA 结构通式)、`82` (OECD PFAS 消防泡沫结构通式)、`App.1-6` 部分无 CAS 反应盐/混合物组别 —— 严禁伪造 CAS 或使用 `METRIC:`，除已安全展开的核心代表 CAS 外，全量写明于 `regulation.profile`。
- **同 CAS 跨条款重合**：仅以 `(group_code, cas_no, rule_mode)` 判定时存在 534 组重合；一旦采用显式 `scope`（带条款号与场景前缀，如 `Entry 28 ...` vs `Entry 72 ...` vs `Entry 77 ...`），重合数为 **0**。

## 2. L2 / L3 通用修复方案（双轨 Q3 与 Class D 验证）

### 2.1 修复 `CONDITIONAL` + `limit_value: None` 在 `bounds > 0` 时误判 `FAIL`
- **问题位置**：`src-tauri/src/core/report.rs` `evaluate_single_rule` 的 `(Some(bounds), None)` 分支（第 593–630 行）。
- **修改方式**：
  ```rust
  (Some(bounds), None) => {
      if is_whitelist {
          (CheckOutcome::Pass, "列入准用白名单，无附加含量上限".to_owned())
      } else if is_conditional {
          (
              CheckOutcome::ReviewRequired,
              format!(
                  "条件受限（实测 {} / 无单一质量限值），需核实适用条件",
                  format_bounds_ppm(bounds)
              ),
          )
      } else {
          // 保留 BLACKLIST + limit_value=None 走 0.0 ppm 零容忍禁用判定（仍判 Fail / Risk / RestrictedWarn）
          match evaluate_concentration_limit(bounds, 0.0, true) { ... }
      }
  }
  ```
- **Q3 与反例验证**：
  1. 结构不变量：`CONDITIONAL` 且无质量分数限值（`None`）在语义上表示按迁移率/挥发释放/特定用途管控，不能从质量百分比推出 `Fail`。
  2. 删去特定法规样本依然成立（同样适用 BSBL / TSCA / GB 工艺与释放量型 `CONDITIONAL` 规则）。
  3. L1 无法无中生有替代：若在 L1 填入虚假数字（如 `999999`）会污染 `限值` 列且失真。
  4. 假阳性反例（FP）：全禁止物质（如石棉 `Entry 06`、CIT/MIT）`rule_mode` 为 `BLACKLIST`，`is_conditional == false`，检出仍判 `Fail`。
  5. 假阴性反例（FN）：镍迁移 `Entry 27` 或甲醛释放 `Entry 77` 且若同 CAS 亦命中 `Entry 72 (75 ppm)`，取最高严重度后超限仍判 `Fail`，仅触发条件类条目时稳定判 `ReviewRequired`（`"限用条件"`）。

### 2.2 精确门控 `group_hits` 同组加和边界，防止纯分类组别误杀
- **问题位置**：`src-tauri/src/core/report.rs` `evaluate_compliance_report`（第 420–432 行）及 `ReportRuleSpec`。
- **修改方式**：
  - `ReportRuleSpec` 增加可选字段 `#[serde(default)] pub group_kind: Option<String>`（现有结构体字面量/JSON 缺省时为 `None`）。
  - `src-tauri/src/lib.rs` 在读取 `detail` 后建立 `group_code -> kind` 哈希映射写入 `ReportRuleSpec.group_kind`。
  - `evaluate_compliance_report` 仅当 `rule.rule_mode == "GROUP_SUM" || rule.group_kind.as_deref() == Some("ELEMENT")` 时进入 `group_hits` 跨 CAS 加和桶；其余共享分类 `group_code` 的 `BLACKLIST`/`CONDITIONAL`/`WHITELIST` 规则仅作按规则核查，并在有多行相同 `cas_no` 时进入 `duplicate_cas_hits`（保证“同一物质拆行累加”仍有效，不同物质不被无端合并）。
- **Q3 与跨法规回归验证**：
  - `EU_ROHS` / `CN_ROHS`：`ELM_*` 为 `kind = "ELEMENT"`、`GRP_PBB`/`GRP_PBDE` 为 `rule_mode = "GROUP_SUM"` -> 100% 保持同元素/同系物加和警示。
  - 既有单元测试 `GRP_PBBS`：`rule_mode = "GROUP_SUM"` -> 100% 保持。
  - `EU_REACH_SVHC` / `BSBL` / `EU_REACH_ANNEX_XVII`：多物质共用同一分类浏览 `GROUP`（例如 `50-00-0` 甲醛 75 ppm + `127-19-5` DMAC 3000 ppm 在 `Entry 72`，或 `110-54-3` + `1478-61-1` 在 `SVHC`）不再互相加和与 `1 ppm` 比对误判全报告 `Fail`；真正法定加和的 `Entry 51/52/68/73/79/46a/20`（`GROUP_SUM`）及元素总量 `Entry 23/47/63`（`ELEMENT`）继续准确加和。

## 3. L1 `EU_REACH_ANNEX_XVII` 分组与规则映射设计
1. **法定总和 / 元素总量组（触发跨 CAS 加和）**：
   - `GRP_AXVII_E20_TRIORGANOTIN`（`GROUP`, `GROUP_SUM`, 1000 ppm Sn）
   - `GRP_AXVII_E20_DBT`（`GROUP`, `GROUP_SUM`, 1000 ppm Sn）
   - `GRP_AXVII_E20_DOT`（`GROUP`, `GROUP_SUM`, 1000 ppm Sn）
   - `GRP_AXVII_E23_CD`（`ELEMENT`, `BLACKLIST`, 100 ppm Cd）
   - `GRP_AXVII_E46A_NPE`（`GROUP`, `GROUP_SUM`, 100 ppm NPE 纺织洗涤水排放）
   - `GRP_AXVII_E47_CR6`（`ELEMENT`, `BLACKLIST`, 水泥/皮革 Cr(VI)）
   - `GRP_AXVII_E51_PHTHALATES`（`GROUP`, `GROUP_SUM`, DEHP+DBP+BBP+DIBP 1000 ppm）
   - `GRP_AXVII_E52_PHTHALATES`（`GROUP`, `GROUP_SUM`, DINP+DIDP+DNOP 1000 ppm）
   - `GRP_AXVII_E63_PB`（`ELEMENT`, `BLACKLIST`, 500 ppm Pb，含 2026 渔具/铅弹口径说明）
   - `GRP_AXVII_E68_PFCA_ACIDS`（`GROUP`, `GROUP_SUM`, C9–C14 PFCA 及盐 0.025 ppm）
   - `GRP_AXVII_E68_PFCA_REL`（`GROUP`, `GROUP_SUM`, C9–C14 PFCA 相关物 0.26 ppm）
   - `GRP_AXVII_E73_TDFAS`（`GROUP`, `GROUP_SUM`, TDFAs 0.002 ppm）
   - `GRP_AXVII_E79_PFHXA_ACIDS`（`GROUP`, `GROUP_SUM`, PFHxA 及盐 0.025 ppm）
   - `GRP_AXVII_E79_PFHXA_REL`（`GROUP`, `GROUP_SUM`, PFHxA 相关物 1.0 ppm）
2. **分类管理分组（`kind = "GROUP"`，`BLACKLIST` 或 `CONDITIONAL`，仅单物质判定）**：
   - `GRP_AXVII_CMR_PUBLIC`（Entries 28/29/30 + `(EU) 2025/1731` App.1–6 公众供应禁令）
   - `GRP_AXVII_E27_NICKEL`、`GRP_AXVII_E18_19_62_HG_AS`、`GRP_AXVII_E16_17_PB_PAINT`（油漆铅碳酸盐/硫酸盐条件禁用）
   - `GRP_AXVII_TEXTILE_CMR`（Entry 72）、`GRP_AXVII_TATTOO_INKS`（Entry 75 App.13）
   - `GRP_AXVII_AROMATIC_AMINES_AZO`、`GRP_AXVII_PAHS_TAR`、`GRP_AXVII_SOLVENTS_VOC`、`GRP_AXVII_DIISOCYANATES_AMINES`（含 Entry 56/60/74 培训阈值）、`GRP_AXVII_PHENOLS_SURFACTANTS`（含 Entry 46/66）、`GRP_AXVII_AMMONIUM_SALTS`、`GRP_AXVII_FLAME_RETARDANTS`、`GRP_AXVII_FIBRES_MINERALS`、`GRP_AXVII_POPS_HALOGEN`、`GRP_AXVII_SILOXANES`（D4/D5/D6 Entry 70）、`GRP_AXVII_BIO_TOXINS_MISC`。
3. **Rule Key 唯一性与中文词库**：
   - 每条规则均附 `Entry XX ...` 明确 `scope`，确保零 `duplicate rule key`；
   - 将 1,768 条 `iecsc_cas_catalog.tsv` 中缺失的合法 CAS 简体中文/英文名追加至 `schemas/catalogs/iecsc_cas_catalog.tsv` 并运行 `scripts/generate_manifest.py` 刷新 `schemas/manifest.json`，实现端到端离线+在线更新完全对齐。

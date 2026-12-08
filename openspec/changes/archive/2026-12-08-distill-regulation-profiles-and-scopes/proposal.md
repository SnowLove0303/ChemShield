# Change: 按通俗少字标杆重写法规说明与适用范围，并将法规详情说明默认收起（A+1）

## Why
1. **`[ISSUE-04]` 法规说明长篇堆砌且含研发术语**：`EU_REACH_ANNEX_XVII`（2,568 字）、`EU_REACH_SVHC`（1,275 字）与 `BSBL`（1,253 字）的 `profile` 充满研发内部枚举词（`BLACKLIST`/`GROUP_SUM`/`CONDITIONAL`/`METRIC`）与成串条例编号，远超标杆 `EU_ROHS`（344 字），普通业务人员难以阅读理解。
2. **`[ISSUE-05]` 规则清单「适用范围」多字段竖线拼接难懂**：上述三部法规的 `scope` 将限值、生效日、豁免条款、检测方法以 `|` 全部串入窄列（其中 `Annex XVII` 平均 245.8 字、最高 354 字），导致每行表格被拉高成 4 行文字墙，完全失去可读性。
3. **`[ISSUE-06]` 详情页上方说明块默认展开挤压首屏**：依据用户 Gate 1 `A+1` 裁定，进入法规详情页时说明块应默认收起，点击「详情」再按需展开。

## What Changes
- **L1 法规说明与适用范围通俗精简（`schemas/regulations/{eu_reach_annex_xvii,eu_reach_svhc,bsbl}.json`）**：
  - 将三部法规的 `profile`（`source_ref`、`applicable_scenarios`、`controlled_objects`、`core_requirements`、`exemption_rules`、`calculation_method`）重写为与 `eu_rohs.json` 一致的通俗业务中文（每项 1 句核心大白话，彻底删除 `BLACKLIST`/`GROUP_SUM`/`CONDITIONAL`/`METRIC` 等内部术语与冗余列表，整体控制在 ~350–520 字，并完整保留法规核心约束与既有测试关键断言词）；
  - 将三部法规全量规则的 `scope` 提纯为极简中文场景短语（去掉重复限值、日期、检测方法及 `|` 拼接墙：`Annex XVII` 保留 `第XX条 · 适用产品/情景` 约 12–28 字、`SVHC` 保留 `SVHC #编号 · 危害属性` 约 12–20 字、`BSBL` 保留材质与核心限定短语约 2–22 字），确保 100% 规则、CAS、限值、`rule_mode` 与分组编码不变且零 `duplicate rule key` 冲突；
  - 重新生成 LF 版 `schemas/manifest.json`（`--check` 通过）并幂等更新 `output/compliance.db` 与 `output/schemas/`。
- **L4 详情页说明默认折叠与 v1.0.4 发版（`src/components/RegulationDetailView.tsx`, 版本文件）**：
  - 将 `profileExpanded` 默认值调整为 `false`（切换法规时重置为收起），首屏直接聚焦摘要条与管控清单；
  - 升级版本号至 `1.0.4`，完成全量验证并发布 `v1.0.4` 使线上热更新（LF 清单）与客户端同步就绪。

## Impact
- **拟变清单**：`schemas/regulations/{eu_reach_annex_xvii,eu_reach_svhc,bsbl}.json`、`schemas/manifest.json`、`output/compliance.db`、`output/schemas/`、`src/components/RegulationDetailView.tsx`、`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`openspec/specs/{regulation-pack-standard,regulation-library}/spec.md`。
- **Zero-Touch 保持现状清单**：`src-tauri/src/`（Rust L2 核心引擎、同步校验与数据库代码 0 改动）、`schemas/regulations/{eu_rohs,cn_rohs}.json`、`schemas/catalogs/iecsc_cas_catalog.tsv`、`cas_catalog.db`、全部规则 CAS/限值/`rule_mode`/分组编码 0 改动。

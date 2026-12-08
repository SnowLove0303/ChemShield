# Change: 全量清零法规文案中的未翻英文、导表黑话与晦涩缩写，并固化可机检可读性门禁

## Why
1. **`[ISSUE-07][ISSUE-08]` 普通人完全看不懂的未翻英文与导表遗留黑话**：全量扫描 5 部法规库发现，在说明文字、分组名与「适用范围」中仍残存大量非人类可读表述——例如 `bsbl.json` 中的 `Textiles / Down-feather / Polymer parts / Metal parts · MCCP 相关成员 · 继承MCCP限值(#92)`、`单一物质列于 Annex`、`原文件列两个 CAS`、`含源表限值脚注*`、`Usage ban`、`Goal:`、`物质组，内容延续至第16页`、`All`；`eu_reach_svhc.json` 中的 `ELOC`、`家族代表`、`SVHC #170`；`eu_reach_annex_xvii.json` 中的 `DNEL`、`CCA木材`、`前体物`、`Entry 20`；甚至 `eu_rohs.json`/`cn_rohs.json` 中的 `Annex III`。
2. **`[ISSUE-09]` 两碰缺陷缺少自动校验防线**：若只做局部字符串替换而无自动化检查，仍可能漏掉个别行号或后续扩库复发（按 Ps-openspec 原则下沉为确定性脚本校验门禁）。

## What Changes
- **五部法规「全中文 + 说人话」彻底改写（`schemas/regulations/*.json`）**：
  - **`bsbl.json`、`eu_reach_svhc.json`、`eu_reach_annex_xvii.json`、`eu_rohs.json`、`cn_rohs.json`**：
    - 全面翻译所有英文材质/场景短语（如 `Textiles / Down-feather / Polymer parts / Metal parts` → `纺织品、羽绒、塑料及金属部件`；`Usage ban` → `禁用`）；
    - 100% 清除一切导表过程黑话、行号、竖线 `|` 与中圆点 `·` 拼接拼接符（`继承...(#92)`、`单一物质列于 Annex`、`原文件列两个 CAS`、`内容延续至第16页`、`同上`、`脚注*`、`家族代表`、`Annex III`、`Entry XX` 等），全部改写为流畅自然的中文短句（仅用逗号、顿号、分号与括号断句，不用 `·` 分栏拼接）；
    - 将生僻合规黑话全部改写为非化工专业也能一眼看懂的日常业务中文（`DNEL` → `工人安全防护限值`、`ELOC` → `同级高关注危害`、`CCA木材` → `防腐浸渍木材`、`前体物` → `可衍生转化相关物质`、`SCIP` 附带清晰中文解释等），并同步提纯所有 `groups[].name_zh` 与 `profile`；
    - 保持全部合法 CAS 号、数值限值、规则模式与分组编码 100% 不变且零 `duplicate rule key` 冲突。
- **L2 静态可读性门禁固化 (`scripts/check_pack_readability.py`)**：
  - 新增零外部依赖确定性审计脚本，对 `schemas/regulations/*.json` 的 `profile`、`groups[].name_zh` 与 `rules[].scope` 强制检查：0 迁移行号/黑话、0 未翻英文场景词、0 生僻术语、0 竖线 `|` 与中圆点 `·` 拼接。
- **同步发版 `v1.0.5`**：
  - 刷新 LF 版 `schemas/manifest.json`，导入 `output/compliance.db`、同步 `output/schemas/`，升版并发布 `v1.0.5` 与实测验证远端 SHA-256。

## Impact
- **拟变清单**：`scripts/check_pack_readability.py`（新建 L2 守卫脚本）、`schemas/regulations/{bsbl,eu_reach_annex_xvii,eu_reach_svhc,eu_rohs,cn_rohs}.json`、`schemas/manifest.json`、`output/{compliance.db,schemas/,*}`、`package.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`openspec/specs/regulation-pack-standard/spec.md`。
- **Zero-Touch 保持现状清单**：`src/`（全部前端 React UI 组件与样式 0 改动）、`src-tauri/src/`（Rust 核心引擎、同步逻辑与数据库代码 0 改动）、`src-tauri/tests/`（既有 28 项测试 0 弱化/保留全部断言）、`schemas/catalogs/iecsc_cas_catalog.tsv` 与 `cas_catalog.db`。

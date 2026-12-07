<div align="center">
  <img src="src-tauri/icons/128x128.png" width="76" height="76" alt="ChemShield Logo" />
  <h1>ChemShield</h1>
  <p><strong>通用级化学物质法律法规合规核查桌面工作台</strong></p>
  <p><em>A Local-First, Pluggable Chemical Regulatory Compliance Workbench Built with Tauri 2, Rust, React &amp; SQLite</em></p>
  <p>
    <a href="https://github.com/SnowLove0303/ChemShield/releases/tag/v1.0.0">Release v1.0.0</a> ·
    <span>Tauri 2 + Rust + React 19</span> ·
    <span>4 部权威法规 · 1,968 条受限规则 · 51,541 条离线 CAS 中文词典</span>
  </p>
</div>

---

## 产品简介

**ChemShield** 是一款面向化工原料、高分子材料、纺织皮革与电子电器供应链的纯本地离线合规筛查与法规管理桌面应用。系统采用 **L0–L4 分层与可插拔 L1 法规数据包**架构：将所有法规限值、豁免条件、物质分组与中英文词典彻底数据化外部沉淀，核心评估引擎不硬编码任何具体法规，无需改码即可通过标准 JSON 法规包持续扩展全球新法规。

### 核心能力

- **严谨的 CAS 校验与多格式浓度解析**
  - 内置标准 CAS 注册号格式与最后一位校验位算术校验，拦截非法 CAS 录入；
  - 支持精确值、范围区间（如 `10~50`、`0.1-0.5%`）、不等式（`<0.01%`、`≤100 ppm`、`>0.1%`）与空白定性查限值，自动在 `%`、`ppm`、`mg/kg` 间换算并采用保守边界判定。
- **全量受限警示与可解释报告**
  - 区分 **超标 (`Fail`)**、**待核实 (`Risk`)**、**限用条件 (`ReviewRequired`)**、**受限 (`ControlledQualitative`)**、**受限警示 (`RestrictedWarn`)** 与 **未受控 (`NotListed`)**；
  - **命中即警示**：只要输入 CAS 列入目标法规受限清单，即使含量低于阈值（如 RoHS 下铅含量 `100 ppm <= 1000 ppm`、BSBL 下受控助剂未超限），仍强制标黄发出 **“受限警示”** 并附带具体限值与条件说明，杜绝低值漏检；
  - **分组/重复加和预警**：同一法规下多组分命中同一管控组或同 CAS 多情景时，自动执行保守求和复核并给出 `GroupAggregationWarning`。
- **三层离线中文 CAS 词库与别名展示**
  - 基于 **51,541 条** 离线 SQLite 词典（覆盖 IECSC 基准名录、常用化工俗名/别名、`EU_REACH_SVHC` 253 项及 `BSBL v8.0` 全部受限物质），支持自定义手工覆盖（`MANUAL` > `IECSC`/`WIKIDATA` > `MATCHED_RULE`），在报告与输入框直接展示中文名、英文名与常用别称。
- **全景法规库与结构化法规概览**
  - 支持按国家/地区、行业分类与关键词快速筛选，内置法规五要素合规指南（适用情况、管什么、限值要求、例外豁免、怎么算/测）及“分组 / 平铺”双视图规则检索。
- **项目留痕与零源码扩展**
  - 支持将产品型号与合规核查结果归档至本地 SQLite 项目目录；新法规仅需按 [regulation-pack.schema.json](schemas/regulation-pack.schema.json) 编写 JSON 即可一键导入。

---

## 内置法规矩阵（v1.0.0）

当前发行版内置运行库 `compliance.db` 共收录 **4 部权威法规、49 个管控组别、1,968 条核查规则**：

| 法规代号 | 法规全称 | 地区 / 行业 | 组别数 | 规则数 | 核心覆盖与特点 |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **`CN_ROHS`** | 中国电器电子产品有害物质限制使用标准（GB/T 26572-2011 第1号修改单 / GB 26572-2025） | `CN` / `电子电器` | 10 | 111 | 覆盖 10 大受限元素/阻燃剂/邻苯及其代表化合物 CAS 规则（镉 `100 ppm`，其余 `1000 ppm`） |
| **`EU_ROHS`** | 欧盟 RoHS 2.0 限制物质指令（2011/65/EU & (EU) 2015/863） | `EU` / `电子电器` | 10 | 111 | 覆盖欧盟 RoHS 10 项核心管控物及典型化合物（支持同物质跨元素多规则如铬酸铅同时命中 Pb 与 Cr(VI)） |
| **`EU_REACH_SVHC`** | 欧盟 REACH 法规高度关注物质 (SVHC) 授权候选清单（EC 1907/2006 · 2026-02 第36批 253项） | `EU` / `通用` | 4 | 344 | 按 Article 57 四大危害分组，包含第 36 批正己烷 (`110-54-3`)、双酚 AF (`1478-61-1`) 及 18 项家族代表 CAS，统一 `1000 ppm (0.1% w/w)` 并载明 Art.33 / Art.7(2) / SCIP 义务 |
| **`BSBL`** | bluesign® 体系黑色限值清单（BSBL v8.0 · 2026-08-27） | `GLOBAL` / `通用,纺织皮革,高分子材料,化学助剂` | 35 | 1,402 | 覆盖 1,355 个去重合法 CAS（主清单 + Annex I 全量穿透展开），统一 `ppm` 换算，保留多材质分情景规则并将 `Monitoring` 监控项映射为 `CONDITIONAL` 限用条件核查 |

> 离线 CAS 词典明细：主词库源文件 [iecsc_cas_catalog.tsv](schemas/catalogs/iecsc_cas_catalog.tsv)（`51,486` 行）与编译运行库 `cas_catalog.db`（`51,541` 条记录），保证上述内置法规全量 CAS 100% 具备简体中文名称解析。

---

## 快速使用（v1.0.0 绿色发行版）

如果您仅需直接在 Windows 桌面使用，无需配置任何开发环境：

1. 前往本仓库 [Releases 页面](https://github.com/SnowLove0303/ChemShield/releases/tag/v1.0.0) 下载 **`ChemShield-v1.0.0-win-x64.zip`**；
2. 解压至本地任意目录（保持压缩包内目录结构完整）：
   ```text
   ChemShield-v1.0.0-win-x64/
   ├── ChemShield.exe        # 主程序（内嵌前端资源）
   ├── compliance.db         # 预编译 4 部法规与 1,968 条规则 SQLite 数据库
   ├── cas_catalog.db        # 预编译 51,541 条中英文 CAS 离线词典
   └── schemas/              # 原始 L1 法规 JSON 与 TSV 词库源包
   ```
3. 双击 `ChemShield.exe` 即可离线运行。

---

## 技术栈与项目结构

- **桌面端内核**：Rust (2021) · Tauri v2 · `rusqlite` (bundled SQLite) · `serde` / `serde_json`
- **前端界面**：React 19 · TypeScript 5.8 · Vite 6 · `lucide-react` · 本地打包 `Inter` / `JetBrains Mono` / `Noto Sans SC` 字体
- **分层架构**：遵循 `AGENTS.md` 中的 L0–L4 分层与防硬编码原则

```text
ChemShield/
├── src/                        # [L4] React 前端页面与组件（CAS 录入/报告、法规库、项目记录）
├── src-tauri/
│   ├── src/
│   │   ├── core/               # [L2] 纯算法合规核查引擎（cas.rs, report.rs，零 DB 依赖）
│   │   ├── domain/             # [L3] L1 法规数据包校验与事务导入器（regulation_pack.rs）
│   │   ├── infra/db/           # [L3] SQLite 存储层与离线 CAS 词库检索（repo.rs, catalog.rs）
│   │   └── bin/import_packs.rs # 法规包批量导入 CLI 工具
│   └── tests/                  # 数据库 Schema 与真实法规包集成测试（db_schema_tests, regulation_pack_tests）
├── schemas/
│   ├── regulation-pack.schema.json  # L1 法规数据包 JSON Schema 契约
│   ├── regulations/            # L1 权威法规数据包（cn_rohs, eu_rohs, eu_reach_svhc, bsbl）
│   └── catalogs/               # 离线 CAS 词典源表（iecsc_cas_catalog.tsv）
├── docs/                       # 架构说明、SVHC 调研与 BSBL 清洗审计报告
├── scripts/                    # 词库构筑与合并脚本（build_cas_catalog.py）
└── openspec/                   # 需求规格、设计台账与历史归档（OpenSpec）
```

---

## 本地开发与构建

### 环境依赖
- **Node.js** 18+ 与 **pnpm**
- **Rust** 工具链（含 `cargo` / `clippy`）与 Windows MSVC 构建工具
- WebView2（Windows 10/11 通常已预装）

### 常用命令

```powershell
# 1. 安装前端依赖
pnpm install

# 2. 启动 Tauri 桌面开发模式（前端热更新 + Rust 后端）
pnpm tauri dev

# 3. 静态类型检查与前端生产构建
pnpm build

# 4. Rust 代码 lint 与全套单元/集成测试
cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri\Cargo.toml

# 5. 构建 Windows Release 可执行程序（产物位于 src-tauri\target\release\ChemShield.exe）
pnpm tauri build --no-bundle
```

### 导入或扩展自定义 L1 法规包

按照 [schemas/regulation-pack.schema.json](schemas/regulation-pack.schema.json) 编写新的 `.json` 法规包后，无需修改任何前端或 Rust 代码，直接通过内置导入器热更新数据库：

```powershell
cargo run --manifest-path src-tauri\Cargo.toml --bin import_packs -- output\compliance.db schemas\regulations\your_regulation.json
```

---

## 文档索引

- [数据库架构设计 (docs/database-schema.md)](docs/database-schema.md)
- [L1 法规包标准规范 (docs/regulation-pack-standard.md)](docs/regulation-pack-standard.md)
- [BSBL v8.0 清洗审计报告 (docs/bsbl_cleaning_report.json)](docs/bsbl_cleaning_report.json)
- [REACH SVHC 253 项调研底稿 (docs/svhc_253_research.json)](docs/svhc_253_research.json)

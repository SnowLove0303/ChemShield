## 1. L1 离线常见中文名/工业别名词库构建与迁移
- [x] 1.1 编写可复现脚本 `scripts/build_cas_catalog.py`，合并 MIT 授权 IECSC `synonym_cn`（6,132 条中文同义名）与公开 CC0 Wikidata `P231` 简体中文常见名/缩写，去重、剔除与标准主名重复项后生成 4 列 `schemas/catalogs/iecsc_cas_catalog.tsv`
- [x] 1.2 在 `src-tauri/src/infra/db/catalog.rs` 中为 `cas_catalog` 补充幂等 `aliases_zh` 列迁移、3/4 列 TSV 兼容导入及旧库别名自动补填逻辑（保留既有 `MANUAL` 修订记录与原有 `aliases_zh`），并新增 Rust 单测验证迁移与保留语义
- [x] 1.3 重新生成预置 `output/cas_catalog.db` 并抽检 `108-01-0`、`111-76-2`、`5131-66-8`、`102-71-6`、`872-50-4`、`117-81-7`、`7732-18-5` 的主名与 `aliases_zh`

## 2. L2 / L3 结构体扩展与 API 透传
- [x] 2.1 在 `src-tauri/src/core/report.rs` 为 `CasNameMetadata`、`ReportInputRowSummary`、`ComplianceCheckItem` 增加 `aliases_zh` / `substance_aliases_zh` 字段并补充单元测试
- [x] 2.2 更新 `src-tauri/src/lib.rs` 中 `save_cas_catalog_entry` / `resolve_cas_names` 与 `src/services/cas.ts`、`src/services/report.ts` 类型及在线回退逻辑，透传 `aliases_zh` / `substance_aliases_zh`

## 3. L4 共享名称单元组件、方案 A 轻量别名提示与输入表改名
- [x] 3.1 新增共享组件 `src/components/SubstanceNameCell.tsx`（及配套样式 `src/styles/tokens.css`），按方案 A 渲染主名称 + 单行浅色 `常用名：...` 提示（仅在存在去重后非空别名时展示）+ 完整悬停 `title` + 悬停 `改名` / `补充中文名` / `联网查名称`
- [x] 3.2 在 `src/components/CasCheckView.tsx` 与 `src/components/ComplianceReportView.tsx`（含「按法规查看」和「按物质汇总」视角）接入常见别名展示与输入表内联改名联动，且维持 0 条 UI-Slop 违规

## 4. 全链路验证、发布产物与闭环归档
- [x] 4.1 运行 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs` 全绿验证
- [x] 4.2 构建更新 `output\ChemShield.exe`（同步 `output\cas_catalog.db` 与 `output\schemas`），使用无头 Edge 对输入表与报告页截图并直读真图审验行高与常见名展示
- [x] 4.3 完成 `openspec archive` 与 `openspec validate --all --strict` 校验并提交 Git

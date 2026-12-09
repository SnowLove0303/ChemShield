## 1. L1 规则元数据标准与 12 部法规精细化标注
- [x] 1.1 扩展 `schemas/regulation-pack.schema.json` 支持可选 `control_type` 与 `applicable_tags` 字段，并在 `src-tauri/src/infra/db/` 与 `regulation_pack.rs` 幂等迁移 `regulation_rules.rule_meta_json` 列（严格保持 5 张表不变）
- [x] 1.2 编写 `scripts/enrich_rule_metadata.py` 对 12 部法规包的条件/无单一限值条款进行 `control_type` 与正交 `applicable_tags` 标注，重生成 `schemas/manifest.json` 并通过 `check_pack_readability.py` 与 `generate_manifest.py --check`

## 2. L2 通用场景过滤与直白判定引擎（Class D 零硬编码）
- [x] 2.1 在 `src-tauri/src/core/report.rs` 新增 `ControlType`、`ScenarioProfile`、`CheckOutcome::NotApplicable`（`场景不适用`）与纯集合交集判定 `rule_matches_scenario`，彻底替换 `"条件受限（实测 ... / 无单一质量限值），需核实适用条件"` 为基于 `control_type` + `scope` 的直白结论说明，并补全单元测试
- [x] 2.2 在 `src-tauri/src/domain/report_service.rs`、`src-tauri/src/domain/project_service.rs`（兼容 `NotApplicable` 标签）与 `src-tauri/src/lib.rs` 透传可选 `scenario_profile` 参数

## 3. L4 桌面端场景选择、直白报告与法规库展示
- [x] 3.1 更新 `src/services/report.ts`、`src/services/regulations.ts` 与 `src/components/CasCheckView.tsx`：在「选择比对法规」弹窗增加可选紧凑「产品场景」筛选栏（销售对象/产品领域/接触场景）
- [x] 3.2 更新 `src/components/ComplianceReportView.tsx`、`src/components/RegulationLibraryView.tsx` 与 `src/styles/tokens.css`：报告结论列主次分明呈现管控类型与直白条件依据、支持多条命中条款展开查看、静默归档 `场景不适用` 行，法规库限值列直白呈现无单一数值条款的管控性质

## 4. 全链路验证、OrthoAudit、归档与打包
- [x] 4.1 跑通 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`npm run build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`check_pack_readability.py`、`generate_manifest.py --check` 与独立 L2 通用性审查，完成 OpenSpec 归档与严格校验

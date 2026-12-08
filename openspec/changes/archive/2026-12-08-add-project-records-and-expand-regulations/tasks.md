## 1. L1 6 大法律法规体系调研与标准化打包
- [x] 1.1 Swarm 调研与核验第一批次 3 部法规底稿（`AfPS GS 2019:01 PAK`、`EU POPs (EU) 2019/1021`、`US TSCA PBT 5项`）落盘 `docs/*.json`
- [x] 1.2 Swarm 调研与核验第二批次其余法规底稿（`US CA Prop 65 高频工业清单`、`中国强制国标 GB 30981/33372/38507`、`ZDHC MRSL v3.1`、`HSF-001`）落盘 `docs/*.json`
- [x] 1.3 依据自然可读汉语规范与 `regulation-pack.schema.json` 编译全部 L1 JSON 法规包至 `schemas/regulations/`，按需补齐 `iecsc_cas_catalog.tsv`，更新 `schemas/manifest.json`，并运行 `check_pack_readability.py` 与 `generate_manifest.py --check` 验证全绿

## 2. L1 仓储扩展与 L3 方案 B 项目/历史服务
- [x] 2.1 在 `src-tauri/src/infra/db/repo.rs` 增加事务级联删项目、按 ID 删历史记录、项目下型号/配方聚合摘要与按 ID 获取单条历史快照接口（严守 5 表架构不扩表）
- [x] 2.2 新建 `src-tauri/src/domain/project_service.rs` 并在 `domain/mod.rs` 导出：实现项目 CRUD、方案 B 脱敏快照转换器（剥离全部浓度值）与同型号历史结论比对器
- [x] 2.3 在 `src-tauri/src/lib.rs` 注册项目记录与脱敏快照归档/对比 Tauri 命令，并在测试中守卫法规热更新与批量导包对用户数据表的零侵入隔离

## 3. L4 桌面端「项目记录」工作台与检测双向联动
- [x] 3.1 新建 `src/services/projects.ts` 与 `src/components/ProjectRecordsView.tsx` 并在 `src/App.tsx` 接入：提供项目列表/新建/重命名/删除、项目下型号聚合、历史时间线、脱敏结论详情抽屉、历史对比视图与一键带参重测跳转
- [x] 3.2 升级 `src/components/CasCheckView.tsx` 与 `src/components/ComplianceReportView.tsx`（含修复 >5 部法规时的默认选择体验）：支持绑定当前项目与配方/型号发起检测，以及在报告页一键脱敏归档到「项目记录」
- [x] 3.3 同步样式 `src/styles/tokens.css` 并运行 `check-ui-slop.mjs` 保证少字、低冗余与桌面窗口自适应适配

## 4. 全链路测试、审计、归档与交付同步
- [x] 4.1 编写并跑通 Rust 单元测试与集成测试（`cargo clippy --all-targets -- -D warnings`、`cargo test`、`regulation_pack_tests` 覆盖全部新法规包）及 `tsc --noEmit` / `vite build`
- [x] 4.2 将全部新法规重新生成注入 `output/compliance.db` 与 `output/cas_catalog.db`，执行独立 `/ortho-audit`、`check-anti-hardcoding.mjs` 与 `openspec validate --all --strict`
- [x] 4.3 运行真实应用流程验证（项目记录创建 → CAS 关联检测 → 方案 B 脱敏保存 → 二次变更重检对比 → 法规同步留存），完成 OpenSpec 归档与 Git 提交推送

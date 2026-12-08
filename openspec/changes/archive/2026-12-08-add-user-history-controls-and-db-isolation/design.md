# Technical Design: 用户留档开关、彻底清空、完整留档与多环境库隔离

## 1. 三元分账表 (Ternary Separation Ledger · Axiom 84)

| 分类 | 归属层级 | 模块职责与变更边界 |
| :--- | :---: | :--- |
| **Engine Primitives** | **L2 Core** (`src-tauri/src/core/`) | **零修改**（`git diff == 0`）；规则评估与 CAS 校验保持纯粹通用算法。 |
| **L1 Storage & Distribution** | **L1** (`infra/db/repo.rs`, `.github/workflows/release.yml`) | 1) 新增 `clear_all_project_records`（事务清空 `evaluation_results` + `projects` 并 `VACUUM` 擦除空闲页）；<br>2) 发行包禁止附带预构建 `compliance.db` / `cas_catalog.db`，仅携只读 `schemas/` 让新环境自初始化独立库。 |
| **Application Workflows & Isolation** | **L3** (`domain/project_service.rs` + runtime path resolver) | 1) 新增工作区目录管理与 `user_preferences.json` 持久化（`archive_enabled: bool`）；<br>2) `EvaluationSnapshot` v2.0 支持留存完整 `input_rows` + `ComplianceReport`（同时兼容读取 v1.0 `sanitized` 快照）；<br>3) `ActiveDbPaths` 通过运行时状态持有当前活跃工作区目录，支持免重启切换隔离库并从 `schemas/` 自动建库初始化。 |
| **Thin Desktop Shell** | **L4** (`lib.rs`, `src/components/*`, `tauri.conf.json`) | 1) 生产版路径解析剔除 `cwd` 与共享 `exe_dir` 隐式挂载；<br>2) 在 `CasCheckView` 与 `ProjectRecordsView` 提供「自动留档检测结果」开关、「彻底清空」二次确认框、当前工作区切换/新建选择器、完整含量历史查看与「载入本次物质重测」。 |
| **Sample Fixtures / Tests** | **Tests** (`src-tauri/tests/project_service_tests.rs`) | 测试开关持久化、完整留档与向后兼容读取、彻底清空 + 12 法规零损失、以及两个独立工作区之间 100% 物理隔离不互通。 |

---

## 2. 源码改动通用性四维论证 (Axiom 85)

1. **情境剥离成立性**：L2 `core/` 零改动；L3 偏好读写、彻底清空与独立工作区隔离管理均不依赖特定客户名、产品名或特定法规内容，仅处理泛化工作区标识、`ProjectRecord` 与通用 `ComplianceReport` 结构。
2. **不可外部化理由**：本地用户偏好持久化、`VACUUM` 物理擦除及每用户目录级 SQLite 初始化隔离属于系统级数据安全原语与状态管理机制，无法静态配置表达。
3. **通用不变量声明**：
   - **跨环境零共享不变量**：发行包不含 `.db`；生产构建仅在用户隔离目录或显式 `workspaces/<id>` 初始化私有库；
   - **清空不破坏法规不变量**：`clear_all_project_records` 仅操作用户表（`evaluation_results`、`projects`）并 `VACUUM`，保证 `regulations`/`substance_groups`/`regulation_rules` 行数零变化；
   - **开关阻断不变量**：当 `archive_enabled == false` 时，检测流程绝对不写入 `evaluation_results`。
4. **$\ge 2$ 正交场景验证**：
   - **场景 A（同机双人工作区物理隔离）**：用户 A 创建项目 `Project_A` 与完整浓度检测记录后，切换新建工作区 `User_B`，`list_project_overviews` 返回 `0` 条且仍保有完整 12 部法规；切回默认/A 工作区数据完好无损。
   - **场景 B（留档开关控制 + 彻底清空验证）**：关闭 `archive_enabled` 后检测不入库；开启后自动保存完整含量明细并可比对；触发 `clear_all_project_records` 后 `projects=0, evaluation_results=0` 且 12 部法规全部保留。

---

## 3. 新旧冲突业务确认 (Axiom 87)

- **冲突点**：上一轮经用户同意曾约定“方案 B 脱敏留痕，不保存原始浓度”。本轮用户明确更新指令：*“暂不脱敏，后续要脱敏我再开发”*，要求保留完整检测录入明细并由“是否留档开关 + 彻底清空 + 多环境独立库”保障隐私。
- **处理口径**：直接按用户最新裁定更新 `sqlite-storage` 规格：新建历史归档保存完整 `input_rows` 与完整报告（v2.0），同时保留对已有 v1.0 脱敏快照字段的反序列化兼容，确保零破坏平滑演进。

---

## 4. 拟变清单与保持现状清单（双清单）

### 【拟变范围清单】
- `src-tauri/src/infra/db/repo.rs`（新增 `clear_all_project_records` + `VACUUM`）
- `src-tauri/src/domain/project_service.rs`（完整快照 v2.0 兼容 v1.0、`UserPreferences` 偏好文件读写、`clear_all_user_project_records`）
- `src-tauri/src/lib.rs`（`AppDbState` 改用 `RwLock` 支持切换独立工作区数据库、生产路径严格 per-user 初始化、暴露开关/清空/工作区命令、`seed_regulations_if_empty` 封装复用）
- `src/services/projects.ts`、`src/components/ProjectRecordsView.tsx`、`src/components/CasCheckView.tsx`、`src/components/ComplianceReportView.tsx`、`src/App.tsx`、`src/styles/tokens.css`
- `src-tauri/tests/project_service_tests.rs`、`.github/workflows/release.yml`、`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`（版本号升级为 `1.0.6` 并按需编译最新版本地包）

### 【保持现状承诺清单】
- `src-tauri/src/core/*`（L2 核心引擎）：**零改动**
- `src-tauri/src/infra/db/schema.sql`：保持既有 5 表架构不动
- `schemas/regulations/*.json` 与 `schemas/catalogs/iecsc_cas_catalog.tsv`：保持 12 部法规与 53,292 条词库不变
- 独立 `chemshield_api.exe` CLI/HTTP 接口：保持无状态只读核查能力不变

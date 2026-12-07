## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：
  - `L1 Data & Schema`：`schemas/regulation-pack.schema.json` 定义标准 `profile` 元数据契约；`schemas/regulations/eu_rohs.json` 与 `cn_rohs.json` 填入真实标准化法规说明；`schema.sql`、`infra/db/mod.rs`、`repo.rs` 增加并幂等迁移 `profile_json TEXT` 列及结构化读写。
  - `L2 Core Engine`：`core/cas.rs` 零变动（`git diff == 0`）。
  - `L3 ACL Importer`：`domain/regulation_pack.rs` 透传并清洗 `RegulationProfile`（去首尾空白、全空即归为 `None`），不含任何具体法规硬编码。
  - `L4 Presentation`：`RegulationDetailView.tsx` 通过声明式字段配置映射渲染标准化说明卡片，支持 `收起说明 / 展开说明` 开关并在无 `profile` 数据时优雅隐藏五要素区域。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：`RegulationProfile` 定义的 9 个标准字段（4 个身份补充 + 5 个合规要素）是面向全化学/产品合规域（RoHS、SVHC、Annex XVII、Prop 65、国标 VOC 等）的抽象业务结构，源码与样式不含任何 RoHS 或具体国家/行业判断分支。
  2. **不可外部化理由**：JSON Schema 校验字段、SQLite 存储列迁移及 React 组件声明式结构映射需要类型系统与存储迁移配合，无法仅靠纯运行期未定义 JSON 生效。
  3. **通用不变量声明**：无论法规包携带完整 5 要素、`profile` 仅填部分项、还是完全省略 `profile`（兼容旧包），导入、落库、检索与前端渲染均能保持全链无报错与干净布局，且任意非空更新均同步刷新 `updated_at`。
  4. **正交场景验证（≥ 2）**：
     - **正例（`EU_ROHS` / `CN_ROHS` 完整标准说明）**：身份行显示 `现行有效`、英文名、纯净标准号、主管机构与实施节点；通栏先展示 `适用情形（何时适用）`，下接 `2×2` 四格展示管控对象、判定基准、豁免机制与核算/检测口径，可一键收起说明。
     - **异构正例（第三方简版/无 `profile` 或仅填 `applicable_scenarios` 的 VOC/SVHC 法规）**：`profile` 缺省时自动隐藏空栏位仅保留身份行；部分填写时仅渲染有值条目（不会渲染空标签占位）。
     - **边界/反例（历史旧库迁移 / `regulation-pack.schema.json` 拒绝非法额外键）**：无 `profile_json` 列的旧版 `output/compliance.db` 经 `init_schema` 自动 `ALTER TABLE` 补列无损升级；JSON 中若混入未知 `profile` 键名会被 Schema 拒绝。

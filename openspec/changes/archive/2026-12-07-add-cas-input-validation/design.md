## Architecture & L0–L4 Layering Check
- **三元分账与两阶段契约**：
  - **L0（协议与物理换算常数）**：标准 CAS 校验位权重模 10 算法、百分比到 ppm 的标准数量级换算（`1% = 10,000 ppm`、`1 mg/kg = 1 ppm`）。
  - **L1（可插拔数据）**：目标比对法规清单动态查询自现有 `list_regulations`，不写死法规选项。
  - **L2 Core（`src-tauri/src/core/cas.rs`）**：纯粹输入行校验原语 `validate_cas_batch`，零 DB 引入、零具体法规字面量、零业务逻辑硬编码。
  - **L3 ACL**：无额外适配需要（L4 传入标准字符串行，L2 直接完成规范化）。
  - **L4 Presentation（`lib.rs` + `CasCheckView.tsx`）**：仅负责前端表格编辑状态管理、调用 `validate_cas_inputs` 与渲染通俗状态提示。
  - **与阶段 2（基础核查报告）衔接**：阶段 1 输出的 `ValidatedCasRow`（含 `normalized_cas`、`normalized_ppm`、`assessment_mode`）与勾选的 `selectedRegulationIds` 将作为阶段 2 核查命令的精确只读入参——其中 `QUALITATIVE` 行返回“含量限制要求”，`QUANTITATIVE` 行返回“合规判断结果 + 含量限制要求”。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：`validate_cas_batch` 对任意 CAS 号、任意合法浓度单位（`%`、`ppm`、`mg/kg`）通用成立，不依赖 RoHS 或特定化合物清单。
  2. **不可外部化理由**：CAS 校验位算术检验、跨行重复索引比对及物理单位归一化换算属于 L0/L2 不变量算法。
  3. **通用不变量声明**：无论表格包含 `1` 行还是 `500` 行，规范化全角/破折号后的每行状态严格互斥落入 `EMPTY / VALID / WARNING / ERROR`，`can_run_check` 当且仅当 `error_count == 0 && valid_count > 0` 时为 `true`（重复警告允许提醒但需提示，或由用户决定清理——具体：重复 `WARNING` 允许提醒并支持继续/或提示确认，只有 `ERROR` 阻断提交）。
  4. **正交场景验证（≥ 2）**：
     - **正例（定性与定量混合录入）**：第 1 行输入 `７４３９－９２－１` + `0.05 %` → 规范化 `7439-92-1`、`500 ppm`、`QUANTITATIVE`；第 2 行只输入 `117-81-7`（留空含量） → 合法 `QUALITATIVE`（后续仅查限值要求）。
     - **异构正例（不同单位 `mg/kg`、`ppm` 与重复行）**：`500 mg/kg` 与 `500 ppm` 等价归一为 `500 ppm`；第 3 行再填 `7439-92-1` 自动标记重复提醒并指出关联行号。
     - **边界/反例（错位校验位 / 负值 / 超 `100%` / 全空表）**：`7439-92-2` 提示“校验位有误”；`-5` 或 `120 %` 标记 `ERROR` 阻断发起核查；全空表按钮禁用。

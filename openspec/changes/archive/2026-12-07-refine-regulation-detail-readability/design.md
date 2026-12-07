## Architecture & L0–L4 Layering Check
- **三元分账（Engine / Schema / Fixture）**：
  - `L1 Data`：仅重写 `schemas/regulations/eu_rohs.json` 与 `cn_rohs.json` 中 `version` 与 `profile` 文案，去掉公文冗余与括号堆砌，并重导更新 `output/compliance.db`；Schema 与数据库结构零变动。
  - `L2 Core` / `L3 ACL` / `src-tauri`：`git diff src-tauri == 0`。
  - `L4 Presentation`：重构 `RegulationDetailView.tsx` 与 `tokens.css` 的信息层级与视觉排版（去多层框、F 型左标签行式对齐、减噪顶栏与组别行）。
- **Axiom 85 四维通用性论证**：
  1. **情境剥离成立性**：F 型左标签声明式数组 `PROFILE_ROWS` 与键值槽配置适用于所有具备 `RegulationProfile` 的任意法规（RoHS、SVHC、VOC 等），不含具体法规或文字条件判断。
  2. **不可外部化理由**：HTML/CSS 视觉流排布（单层行式列表 vs 嵌套卡片、顶栏统计归位、组头编码胶囊减噪）属于前端展示结构本身。
  3. **通用不变量声明**：无论 `profile` 中 5 项全填、只填 1 项还是全部为空，所有行均保持左侧固定短标签垂直对齐且无多余边框嵌套、无空行留白。
  4. **正交场景验证（≥ 2）**：
     - **正例（`CN_ROHS` / `EU_ROHS`）**：中文名+短标签一行看清身份，英文名/标准号/机构/时间不拼接不重复，5 行通俗说明沿左侧直线垂直对齐、每行约 1 行简洁清晰；下面 10 组整洁无内部编码干扰。
     - **异构正例（第三方简版或只填 `applicable_scenarios` 与 `core_requirements` 的法规）**：仅渲染有值行，自动隐藏未填行与多余分割线，退化为纯净紧凑抬头。
     - **边界/反例（窄屏 `<= 820px` 或收起说明区）**：窄屏下左标签自动折为上下堆叠且不溢出；点击 `收起说明` 立即折叠整块说明正文，把首屏让给全部 10 组清单。

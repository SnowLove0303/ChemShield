## MODIFIED Requirements

### Requirement: 项目文件夹归档与检测结果检索
The storage layer MUST support creating/listing/renaming/cascade-deleting project folders in `projects` (cleaning linked `evaluation_results` atomically within a transaction on project removal), saving/querying/deleting sanitized evaluation history snapshots in `evaluation_results` linked via `project_id`, and aggregating distinct `model_code` summaries per project without expanding beyond the 5-table SQLite schema or persisting raw formula ingredient concentrations or user-editable ingredient tables per Option B (sanitized audit trail).

#### Scenario: 在项目文件夹下保存并检索型号结果
- **WHEN** 新建项目记录并在其下写入一条含 `model_code` 和 `result_json` 的检测结果
- **THEN** 可按项目 ID 与型号编码检索到该检测结果快照；当项目不存在时外键约束拒绝脏写入。

#### Scenario: 级联删除项目、单条删除历史与方案 B 零浓度脱敏留痕
- **WHEN** 针对同一项目的同一 `model_code`（配方/型号）先后归档两次脱敏结论快照（剔除原始浓度数值与可编辑原料表），对比前后两次快照差异、删除单条历史、或事务级联删除整条项目，以及执行法规包导入更新
- **THEN** 快照 JSON 内零原始配比/浓度值留存；支持倒序查看历史与差异对比；删除项目原子清理全部子历史且无外键异常；法规更新前后已有 `projects` 与 `evaluation_results` 数据 100% 完整保留。

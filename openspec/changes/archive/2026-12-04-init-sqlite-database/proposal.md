# Change: 落地 L1 精简 5 表 SQLite 数据库骨架与基础仓储单元

## Why
根据已确认的 [database-schema.md](../../../docs/database-schema.md)，先在 `.exe` 底座中落实 L1 SQLite 数据持久化层（用户数据层：`projects` + `evaluation_results`，一次性计算不留配方明细；法规库层：`regulations` + `substance_groups` + `regulation_rules`，支持国家/地区与行业筛选），为后续 L2 规则引擎与 L4 UI 接入提供稳定数据底座。

## What Changes
- **新增 L1 数据库初始化与迁移模块**：建立 SQLite 5 张核心表结构与外键/索引约束。
- **新增 L1 基础仓储操作**：
  - 项目文件夹增删改查及重命名；
  - 检测结果留痕写入与按 `project_id` / `model_code` 检索；
  - 法规主表、组别表、规则表的可插拔导入/写入与按 `country_region` + `industry` 过滤检索。
- **保持零 UI 文本与零业务硬编码**：不在源码中硬编码具体法规内容，仅以独立单元测试夹具验证建库、外键约束与跨国家/行业检索。

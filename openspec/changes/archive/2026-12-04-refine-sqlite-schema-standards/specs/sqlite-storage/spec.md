# sqlite-storage Specification Delta

## MODIFIED Requirements

### Requirement: 按国家/地区与行业筛选法规及规则
The storage layer MUST support importing regulation records with single or comma-separated `country_region` and `industry` tags, querying matching regulations by exact token membership, and storing rules with `substance_name`, `rule_mode` (`BLACKLIST`, `GROUP_SUM`, `WHITELIST`, `CONDITIONAL`), `limit_value`, `limit_unit`, and optional `scope`.

#### Scenario: 跨国家与跨行业法规精准过滤
- **WHEN** 库中同时存在不同国家与行业（如 `CN`/`胶粘剂` 与 `EU`/`电子电气,鞋服纺织`）的法规及其规则
- **THEN** 按指定国家与行业令牌查询时仅返回精确包含对应标签的法规及关联规则（含 `substance_name`、`rule_mode`、`limit_value`、`limit_unit`、`scope`），不发生子串误匹配且核心源码无具体法规硬编码。

#### Scenario: 多机制真实法规样本试装验证
- **WHEN** 通过仓储接口写入分别覆盖单项限值（`ppm`）、条件限制（`CONDITIONAL`）、分级多项加和（`AfPS` 类）与体积浓度单位（`g/L`）的样本规则
- **THEN** 全部样本规则无需改动核心源码即可正常入库、按法规检索与回读，`CHECK` 约束拒绝非法 `rule_mode`。

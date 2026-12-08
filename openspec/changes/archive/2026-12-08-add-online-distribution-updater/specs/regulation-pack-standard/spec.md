## ADDED Requirements

### Requirement: L1 法规清单索引与多源安全热更新机制
The system MUST publish `schemas/manifest.json` (generated from active L1 regulation JSON packs and the CAS catalog TSV with exact `sha256` digests) alongside `schemas/update-sources.json`, and MUST provide an L3 sync service supporting multi-source fallback (custom user mirror URL first, then ordered CDN/mirror endpoints), strict SHA-256 verification prior to database mutation, atomic idempotent regulation re-import without modifying `projects`, `evaluation_results`, or `MANUAL` CAS catalog entries, and non-blocking graceful degradation when offline.

#### Scenario: 多源法规热更新与离线/篡改安全防护
- **WHEN** 远端 `manifest.json` 出现新版法规包或新增法规包时，客户端执行检查并触发热更新；或遇到断网、主源不可达或下载内容 SHA-256 不匹配
- **THEN** 有可用镜像时自动切换备用源校验并热导入最新法规与词典且保留全部用户项目记录与 `MANUAL` 别名；断网或校验失败时安全拦截回滚且不阻塞主界面使用。

## 1. L1/L3 完整留档、彻底清空、开关持久化与多环境库隔离
- [x] 1.1 在 `src-tauri/src/infra/db/repo.rs` 新增事务清空 `clear_all_project_records`（删除全部 `evaluation_results` 与 `projects` 后执行 `VACUUM`，保留法规表与规则不变）
- [x] 1.2 升级 `src-tauri/src/domain/project_service.rs`：支持持久化本机 `user_preferences.json`（`archive_enabled` 开关）、完整快照 v2.0（含 `input_rows` 原始含量与完整 `ComplianceReport`，兼容读取 v1.0 脱敏快照）及彻底清空服务函数
- [x] 1.3 改造 `src-tauri/src/lib.rs` 路径解析与 `AppDbState`：生产版本取消 `cwd` 与无约束共享 `exe_dir` 自动挂载，改为按系统用户私有目录或本机多工作区独立初始化空白数据库（从只读 `schemas/` 自动建表导入 12 部法规与词库），并暴露留档开关、彻底清空与工作区切换 Tauri 命令

## 2. L4 桌面工作台交互改造与发布隔离修复
- [x] 2.1 更新 `src/services/projects.ts`、`src/App.tsx`、`src/components/CasCheckView.tsx` 与 `src/components/ComplianceReportView.tsx`：接入全局「自动留档检测结果」开关（ON 自动留档、OFF 禁止落盘），以及支持由历史「载入本次物质重测」
- [x] 2.2 更新 `src/components/ProjectRecordsView.tsx` 与 `src/styles/tokens.css`：展示当前用户独立工作区标识与切换/新建个人库入口、完整含量明细查看、「自动留档」开关及带二次确认防误触的「彻底清空」功能
- [x] 2.3 修改 `.github/workflows/release.yml` 与版本配置（`1.0.6`），确保便携/安装包彻底不内置预建用户数据库文件

## 3. 全链路验证、打包构建、OpenSpec 归档与提交
- [x] 3.1 补全 `src-tauri/tests/project_service_tests.rs` 自动化测试（开关控制、完整留档、彻底清空+12法规无损、多工作区隔离），跑通 `cargo clippy --all-targets -- -D warnings`、`cargo test`、`npm run build`、`check-anti-hardcoding.mjs`、`check-ui-slop.mjs`
- [x] 3.2 本地编译最新版 `1.0.6` 桌面程序与安装包/便携包验证（确保新环境/新目录首启自动初始化洁净库），完成 OpenSpec 归档、严格校验与 Git 推送

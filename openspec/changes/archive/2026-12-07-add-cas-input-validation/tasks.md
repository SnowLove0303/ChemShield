## 1. CAS 输入与输入检测工作台实现（阶段 1）
- [x] 1.1 在 `src-tauri/src/core/cas.rs` 实现 `CasInputRow`、`ValidatedCasRow`、`CasBatchValidation`、`validate_cas_batch` 及完整单元测试（覆盖合法全角、错位校验位、格式错误、重复行、定性/定量单位换算与超 100% 拦截）。
- [x] 1.2 在 `src-tauri/src/lib.rs` 注册暴露 `validate_cas_inputs` Tauri 命令，并在 `src/services/cas.ts` 封装前端调用接口与类型契约。
- [x] 1.3 创建 `src/components/CasCheckView.tsx`（多法规筛选勾选区 + 结构化 CAS 输入编辑表 + 实时检测状态反馈 + 下一阶段核查动作入口），接入 `src/App.tsx` 与 `src/styles/tokens.css`（保持 `项目记录` 纯空白）。
- [x] 1.4 使用无头 Edge 渲染 `CAS输入与核查报告` 页视觉截图核对；运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.5 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。

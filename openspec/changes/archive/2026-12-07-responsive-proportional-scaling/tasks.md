## 1. L4 流体比例壳层与表格列宽重构
- [x] 1.1 在 `src/styles/tokens.css` 中将侧栏宽、工作区内边距、顶部子导航、工具栏控件与输入框尺寸升级为 `clamp()` 协同比例缩放规则，确保缩小时不挤压变形、放大时保持合理密度
- [x] 1.2 为 `.cas-input-table` 启用 `table-layout: fixed` 与 100% 百分比列宽（保护 `CAS 号 *`、`含量`、`单位` 与 `操作` 列永不被挤压裁切，设定安全 `min-width: 740px` 使常规默认窗口零横向滚动条）
- [x] 1.3 为 `.rpt-table` 与新增 `.rpt-table-by-cas`（`src/components/ComplianceReportView.tsx`）配置对应的 `table-layout: fixed` 等比列宽规则，覆盖「按法规查看」与「按物质汇总」双视角

## 2. 跨宽度真图审验与发布
- [x] 2.1 运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo test` 全绿验证
- [x] 2.2 使用无头 Edge 在窄窗（`1000x760`，对齐实际默认桌面窗口）与宽屏（`1440x900`）双分辨率下分别对输入表与报告页截图并直读审验（零横向滚动条、零挤压变形、操作列完全可见），重新打包更新 `output\ChemShield.exe`
- [x] 2.3 完成 `openspec archive` 与 `openspec validate --all --strict` 校验并提交 Git

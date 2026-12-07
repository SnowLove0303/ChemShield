## 1. L4 表格方案 A 居中样式实现
- [x] 1.1 在 `src/styles/tokens.css` 将 `.rpt-table td` / `.reg-detail-table td` 设为 `vertical-align: middle`，并将短属性列（`序号`、`CAS 号`、`原料 / 备注`、`录入含量`、`法规限值`、`国家/地区`、`管控模式`）连同表头设 `text-align: center`，保持多行长文本列左对齐

## 2. 检验、截图审验与发布
- [x] 2.1 运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo test` 全绿验证
- [x] 2.2 使用无头 Edge 分别在 `1000x760` 与 `1440x900` 截图审验居中效果与行重心，更新 `output\ChemShield.exe`
- [x] 2.3 完成 `openspec archive` 与 `openspec validate --all --strict` 校验并提交 Git

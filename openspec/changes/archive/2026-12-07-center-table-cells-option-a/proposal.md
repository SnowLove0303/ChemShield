# Change: 报告与详情表格采用方案 A 居中对齐（全行垂直居中 + 短属性列水平居中）

## Why
当前合规报告表格（`.rpt-table`）及法规详情表格（`.reg-detail-table`）使用 `vertical-align: top` 与全左对齐。当右侧「核查结论」含多行管控说明与适用条件时，左侧 `序号`、`CAS 号`、`原料 / 备注`、`录入含量`、`法规限值` 等短单元格全部悬在每行最顶端左侧，下方留下大片空白导致视觉重心失衡。

## What Changes
- **L4 表格方案 A 均衡对齐 (`src/styles/tokens.css`)**：
  - 将 `.rpt-table td`、`.rpt-table th` 与 `.reg-detail-table td`、`.reg-detail-table th` 统一升级为 `vertical-align: middle`（全行垂直居中），消除短列悬空感；
  - 将短编码与数值列（`.rpt-col-idx`、`.rpt-col-cas`、`.rpt-col-note`、`.rpt-col-input`、`.rpt-col-limit`、`.rpt-col-region` 及 `.reg-detail-table` 对应 `.col-idx`、`.col-cas`、`.col-mode`、`.col-limit`）连同表头做 `text-align: center` 水平居中；
  - 保留 `中文名称`、`命中物质 / 管控组`、`核查结论`、`法律法规` 与 `适用范围` 等多行长文本列左对齐，兼顾齐整重心与多行阅读连贯性。

## Impact
- L4：`src/styles/tokens.css`
- Zero-Touch：`src-tauri/`、`src/components/`、`schemas/` 与数据库零改动。

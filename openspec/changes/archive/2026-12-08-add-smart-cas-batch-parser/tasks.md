## 1. L3 通用批量文本与表格识别引擎
- [x] 1.1 新增 `src/utils/casBatchParser.ts`：实现表头单位继承（`含量%（w/w）`/`ppm`/`mg/kg`）、TSV/CSV/竖线/多空格列结构识别、自然混排与单行多 CAS 抽取、全角与区间/不等式/公差规范化、行首序号防误判与跳过行透明回报
- [x] 1.2 新增 `scripts/test_cas_batch_parser.mjs`：覆盖用户真实表头案例（`聚氨酯分散体`/`去离子水`/`三乙胺`）及 18+ 异构/边界/反例自动化断言

## 2. L4 批量识别大输入框与表格直接粘贴联动
- [x] 2.1 更新 `src/components/CasCheckView.tsx` 与 `src/styles/tokens.css`：在工具栏新增「批量识别」大输入框弹窗（实时识别预览表、缺省单位切换、跳过行查看、追加/覆盖导入），并在表格输入框接入多行/TSV 直接 `Ctrl+V` 智能识别

## 3. 全链路验证、OpenSpec 归档与打包同步
- [x] 3.1 运行解析器自动化测试、`npm run build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`openspec archive` 与 `openspec validate --all --strict`，确认 `src-tauri/src/core/` 零差异

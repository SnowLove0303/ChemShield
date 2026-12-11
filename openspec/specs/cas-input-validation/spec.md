# cas-input-validation Specification

## Purpose
定义「CAS 输入与核查报告」第一阶段的 L2 纯函数 CAS 批量校验、重复检测、可选含量单位换算与定性/定量分流，以及桌面端结构化录入工作台与多法规多选交互规范。

## Requirements

### Requirement: L2 纯函数 CAS 批量校验、重复检测与定性/定量分流
The L2 core module (`core::cas`) MUST provide `validate_cas_batch` accepting structured rows (`row_id`, `cas_no`, optional `content_raw`, `unit`, optional `material_note`) and returning normalized results covering standard CAS check-digit arithmetic, duplicate canonical CAS warnings across rows, non-negative finite concentration validation supporting exact numbers, closed ranges (`-`, `~`, `±`), and unary comparison operators (`>`, `>=`, `<`, `<=` with full-width/half-width normalization across `%`, `ppm`, `mg/kg` converted to `ppm` bounds within `[0, 1,000,000]`), plus structured short fields (`status_label` and `assessment_summary` for split tabular UI rendering alongside `messages`), a pure interval compliance comparator `evaluate_concentration_limit` returning `PASS`, `FAIL`, or `POSSIBLE_EXCEEDANCE`, and assessment mode classification (`QUALITATIVE` when concentration is omitted; `QUANTITATIVE` when valid scalar/range/operator concentration is provided), with zero persistence or business-regulation literals.

#### Scenario: 合法 CAS、校验位错号、重复 CAS 与定性/定量分流检验
- **WHEN** 向 `validate_cas_batch` 传入同时包含全角合法 CAS 含 `%` 浓度（如 `７４３９－９２－１` + `0.05%`）、末位校验位错误 CAS（如 `7439-92-2`）、重复 CAS 与无浓度定性行（如 `117-81-7`）的输入表
- **THEN** 合法行规范化为 `7439-92-1` 并折算为 `500 ppm`（`QUANTITATIVE`）；无浓度合法行判为 `QUALITATIVE`（后续仅返回限值要求）；错位行判为 `ERROR`；重复行标记 `is_duplicate = true`（`WARNING`）且同步产出清晰的 `status_label` 与 `assessment_summary`，全流程零持久化写入。

#### Scenario: 区间范围与比较符号含量输入校验及保守三态合规判定
- **WHEN** 向 `validate_cas_batch` 传入闭区间含量（如 `1-5`、`0.1~0.5`、`5±1`）、全角/半角单边不等式（如 `＞40`、`>=10`、`<0.1`、`≤0.05`）及非法写法（如 `5-1`、`>100`、`<0`），并调用 `evaluate_concentration_limit` 比对目标法规限值
- **THEN** 合法区间与不等式行均判定为 `VALID`（`QUANTITATIVE`）并输出准确的 `concentration_bounds`（`ppm` 上下界与开闭性）；`5-1`/`>100`/`<0` 拦截为 `ERROR`；比对限值时按最严数学区间逻辑稳定给出 `PASS`、`FAIL` 或 `POSSIBLE_EXCEEDANCE`。

### Requirement: 结构化 CAS 输入工作台与多法规多选准备区
The `CAS输入与核查报告` secondary tab MUST keep the main stage focused strictly on the structured editable CAS input table (`序号`, `CAS 号`, `含量`, `单位`, `原料 / 备注`, `中文名称`, `状态`, `核算`, `操作`) backed by `validate_cas_inputs` and `resolve_cas_names` alongside compact optional project/model binding context (`未关联项目` temporary anonymous mode or bound `项目 · 配方/型号`), a persistent local preference toggle controlling whether compliance check results are archived to the user's local project database (`自动留档检测结果` ON/OFF), a smart batch paste recognizer modal (`批量识别`) plus direct multi-line table paste support capable of parsing tabular (TSV/CSV/pipe/space-aligned with header-declared unit inheritance) and free-text chemical lists into normalized `CasInputRow` entries with live preview and transparent skipped-line feedback, and its concise text-only primary action button (`下一步`)—automatically selecting all available regulations on initial load when no explicit manual selection exists (including when regulation count exceeds 5), pre-populating bound project/model metadata, prior selected regulations, and optional saved CAS rows when launched from `项目记录`, and automatically persisting full evaluation snapshots on completion when `archive_enabled` is ON and project/model are bound while strictly writing zero project history records when `archive_enabled` is OFF.

#### Scenario: 逐行结构化录入、实时校验反馈与多法规勾选联动
- **WHEN** 用户在 `CAS输入与核查报告` 页点击 `下一步` 打开 `选择比对法规` 弹窗，拖动标题栏平移窗口位置，输入关键词与国家/行业组合过滤，并在单列逐行列表中勾选目标法规后点击 `开始检测`
- **THEN** 主页以分离的 `中文名称`、`状态`、`核算` 三列清晰回显每行识别结果，不常驻法规选择面板；当存在报错或无有效 CAS 时无法推进；弹窗支持按国家/行业多选法规及 `Esc`/取消返回并保留数据，勾选并点击 `开始检测` 后直接计算并展示精简后的基础核查报告。

#### Scenario: CAS 输入表实时带出常见别名并支持内联固定常用名
- **WHEN** 用户在输入表填入 `108-01-0`、`872-50-4` 与 `7732-18-5`，再悬停 `872-50-4` 的中文名称单元格点击 `改名` 保存为 `NMP`
- **THEN** `108-01-0` 立即显示主名 `2-(二甲氨基)乙醇` 与下方浅色 `常用名：N,N-二甲基乙醇胺 / 二甲基乙醇胺`；`7732-18-5` 保持单行 `水`；`872-50-4` 保存 `NMP` 为首选显示名且伴生字典库 `MANUAL` 记录持久生效。

#### Scenario: 默认非最大化窗口下等比例微缩全列同屏且不挤压输入框
- **WHEN** 用户在约 `1000×760` 默认桌面窗口或拉大至 `1440×900` 宽屏之间动态缩放应用窗口查看 CAS 输入表
- **THEN** 左侧栏宽度、内外边距、字号与 9 列表格按比例协同缩放，`CAS 号`、`含量`、`单位` 与最右侧 `操作` 删除列始终完整可见不变形，常规桌面尺寸下无底部横向滚动条。

#### Scenario: 去符号化表头、轻量化首行引导与护眼字体排版
- **WHEN** 用户打开包含 3 个空行的 CAS 输入台查看界面字体与空白区域
- **THEN** 全局采用现代黑体与等宽编号字体渲染且配色对比柔和；表头不含 `*` 或 `（选填）`；状态列无圆点装饰；第 2 行起保持干净留白无重复示范占位字；弹窗底栏无多余文字说明。

#### Scenario: 从项目记录发起配方检测并脱敏归档检测历史
- **WHEN** 用户在「项目记录」选中项目与配方型号点击「发起检测」或从历史点击「载入本次物质重测」，并在「留档开关」处于开启或关闭状态下完成检测
- **THEN** 开关开启且已绑定项目与型号时检测完成即自动向用户本地库写入完整检测记录（含 CAS 与实测含量明细）并支持再次载入重测；开关关闭时即使绑定项目也绝对不向本地库写入任何历史记录。

#### Scenario: 大输入框批量识别带表头单位继承的表格与自然混排文本
- **WHEN** 用户在「批量识别」大输入框中粘贴含表头单位声明的配方表（如 `化学品名称\tCAS编号\t含量%（w/w）` 与后续 `30-40`、`60-70`、`0.5-2` 数据行）或混排自然文本（含黏连单位、全角符号、多 CAS 同行与非 CAS 说明行），并选择追加或覆盖导入表格
- **THEN** 识别器自动继承表头单位 `%`、准确映射 `CAS 号`、`含量`、`单位` 与 `原料 / 备注`，跳过非 CAS 说明行并在预览中透明展示，写入表格后立即触发中文名查询与合规校验。

### Requirement: Multiline-Cell Column-Block Paste Alignment
The CAS batch paste parser SHALL detect tab-separated multiline column blocks (both unquoted Word/PDF SDS merged-cell pastes and RFC-4180 quoted Excel multiline cells), transpose them by row index into aligned records before standard parsing, and gracefully skip trade-secret/non-CAS rows while preserving normal row-by-row parsing.

#### Scenario: Pasting a 3-column multiline SDS Section 3 block with a trade-secret row
- **WHEN** a user pastes tab-separated multiline blocks where column 1 lists chemical names, column 2 lists `商业机密` followed by CAS numbers, and column 3 lists concentrations
- **THEN** the parser transposes and aligns each valid CAS row with its corresponding concentration and concise material name while skipping the `商业机密` row cleanly.

### Requirement: Drag-Drop & File-Picker SDS / Formula File Ingestion
The `CAS输入与核查报告` input workspace MUST support both native OS file drag-and-drop and toolbar file picking (`导入文件`) for `.pdf`, `.xlsx`, `.xls`, `.csv`, `.tsv`, `.docx`, `.doc`, `.txt`, and `.md` supplier SDS or BOM formula files—extracting structured tabular rows and coordinate-reconstructed PDF lines, filtering false-positive non-CAS identifiers via CAS check-digit verification, detecting image-only/scanned PDFs gracefully without hanging, and prompting to append (deduplicating or adding cleanly) or overwrite when existing CAS rows are already populated.

#### Scenario: Dropping a multi-format supplier SDS or Excel BOM onto the CAS input table
- **WHEN** a user drops or selects an `.xlsx`, `.docx`, `.doc`, GBK `.csv`, or text-layered `.pdf` SDS file containing valid CAS numbers and concentrations (e.g. `30-40%`, `>40%`, `500 ppm`) alongside dates or phone numbers
- **THEN** the parser extracts valid CAS rows with normalized concentrations, units, and concise material names into the input table, filters out non-CAS numbers via check-digit validation, reports transparent import counts, and prompts append vs overwrite if rows already exist.

#### Scenario: Dropping a scanned image-only PDF without embedded text
- **WHEN** a user drops a scanned PDF that contains pages but virtually no extractable text layer
- **THEN** the parser does not freeze or clear existing user rows, and displays a clear actionable notice advising text-layered SDS/Excel/Word files or OCR + batch paste.

### Requirement: Undisclosed / Trade-Secret CAS Input & Parser Recognition
The CAS validator (`core::cas`) and L3 batch/file parsers (`casBatchParser`, `sdsFileParser`) MUST accept L1-configured undisclosed CAS placeholders (`schemas/undisclosed-cas-tokens.json`, such as `商业机密`, `保密`, `CBI`, `Trade Secret`, `Confidential`) in the CAS field as `CasSubjectKind::Undisclosed` (`status = Warning`, `status_label = "缺 CAS"`, `can_run_check = true`) without triggering cross-row duplicate-CAS warnings among separate undisclosed components, while continuing to reject empty CAS rows with concentrations, malformed numeric CAS check digits, and non-ingredient prose sentences.

#### Scenario: Importing a supplier SDS with a trade-secret polymer and valid solvent CAS entries
- **WHEN** a supplier SDS containing `封闭型脂肪族聚异氰酸酯 | 商业机密 | 35-45%` alongside `67-64-1 | 0.1-1%` and `7732-18-5 | 55-65%` is parsed or entered manually
- **THEN** all rows including `商业机密` are preserved in the CAS input table with `can_run_check = true`, `商业机密` displays `缺 CAS`, and numeric checksum errors (e.g. `7439-92-2`) remain blocked.

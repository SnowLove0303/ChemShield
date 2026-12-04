# 水性化合材料法规识别与标准化文档工具（Desktop EXE）全栈需求规格与项目规划

> **架构与方法论基线**：严格遵循《基于通用性的标准开发体系架构方法论（L0–L4 五层架构 × 轻量 DDD）》与 `fullstack-web-planner` 规范（1:1 需求追溯矩阵 RTM + Tauri v2 桌面工程规范 + 分层实施计划）。

---

## 1. 背景与 1:1 需求追溯矩阵 (RTM)

### 1.1 用户原始需求完整记录（SSOT）
1. **产品形态与服务对象**：开发一款 Windows 桌面端可执行程序（`.exe`），主要服务于**水性化合材料企业**的法律法规识别与报告输出。
2. **数据底座规划（初期）**：构建**本地法律法规数据库** + 接入**第三方提供的开放式 API**。
3. **项目与多源 CAS 导入**：支持用户按照**项目 / 型号**维度，通过手动输入或上传**配方 / 文档 / Excel** 等方式，批量导入多个 **CAS 号**进行合规识别。
4. **法规识别与半自定义报告输出**：支持**半自定义的报告文档输出**；报告必须给出具体说明，包括**符合哪些法律法规**，以及**对应法律法规下不含哪些常见物质（一般是组别或单质）**。
5. **标准化工作流集成**：将已有的 **MSDS 标准化工作流** 与 **TDS 标准化工作流** 集成进本 `.exe` 工具中，形成统一桌面工作台。

### 1.2 1:1 需求追溯矩阵 (RTM)

| 需求编号 | 用户原始诉求 | 业务场景与边界 | 核心功能断言 | 可量化验收标准 |
| :--- | :--- | :--- | :--- | :--- |
| **REQ-01** | 开发 Windows `.exe` 桌面工具 | 水性材料企业研发/合规人员在 Windows PC（支持纯离线或内网受限环境）本地运行，无需部署服务器。 | 提供免安装便携版 `.exe` 及 NSIS 一键安装包，默认 `asInvoker` 最小权限运行。 | 双击启动耗时 $\le 3\text{s}$；安装包体积可控；断网状态下核心功能可用。 |
| **REQ-02** | 按项目/型号组织管理 | 研发与合规人员按客户项目与产品型号管理多版本配方及对应合规/MSDS/TDS 产出物。 | 建立 `Project -> Model -> FormulaVersion` 三级树状单一事实源（SSOT），跨模块共享。 | 支持项目/型号的增删改查、版本快照对比；切换型号时自动联动合规与工作流上下文。 |
| **REQ-03** | 多源导入配方/文档/Excel 提取多个 CAS 号 | 用户手头常有非标供应商 Excel、Word/PDF 配方单或纯文本 CAS 列表。 | 支持手动粘贴、Excel/CSV、Word/PDF 批量解析；通过 L3 ACL 清洗脏表头并执行 CAS 校验位校验。 | 准确提取合法 CAS 号及可选含量（wt%/ppm）；异常格式 CAS 号 100% 标红拦截并支持人工修正。 |
| **REQ-04** | 本地法规数据库 + 第三方开放 API | 初期自建高频水性材料法规库，遇未知物质或需最新数据时补充调用外部开放 API。 | 本地 SQLite 法规库优先检索；未命中或触发更新时经 L3 API ACL 异步查询并缓存（TTL）。 | 本地库 1000 条法规规则检索 $\le 200\text{ms}$；外部 API 失败/断网时自动降级并标注数据状态。 |
| **REQ-05** | 法律法规符合性识别 | 根据导入的 CAS 号（及可选含量阈值），判定产品是否符合所选国内外法规。 | L2 通用规则引擎执行正向命中判定（含阈值比较与存在性判定），显式区分未判定与不合规。 | 给出逐条法规的判定结果（`COMPLIANT` / `NON_COMPLIANT` / `UNKNOWN`）及命中 CAS 溯源证据。 |
| **REQ-06** | 识别对应法规下“不含哪些常见物质（组别/单质）” | 客户常要求明确声明不含某类受限物质（如 APEO、邻苯二甲酸酯、重金属单质 Pb/Cd/Hg/Cr(VI) 等）。 | 基于 L1 物质组别/单质映射表，执行反向集合排除算法，自动推导“不含物质清单”。 | 每条通过的法规均可展开具体的“不含物质组别与单质明细”，支持工程师复核微调声明措辞。 |
| **REQ-07** | 半自定义报告文档输出 | 不同客户对报告详略程度、语言、脱敏要求不同，需在标准母版上灵活勾选组装。 | 用户可勾选目标法规、是否展开不含物质明细、是否隐藏配方比例、中英文切换，导出 `.docx`/`.pdf`。 | 导出的 `.docx` 排版无错乱，支持企业抬头/Logo 替换，报告生成耗时 $\le 5\text{s}$。 |
| **REQ-08** | 集成 MSDS 与 TDS 标准化工作流 | 避免在多个工具间重复录入配方与合规信息，在同一个 `.exe` 内完成全套技术文档输出。 | 在 `.exe` 中提供独立导航模块，通过适配器挂载现有 MSDS/TDS 工作流，自动注入项目/CAS/合规数据。 | 选择项目型号后一键带入基础数据；支持本地脚本或外部 API 两种工作流挂载模式。 |

---

## 2. 架构选型与 L0–L4 分层架构拓扑

### 2.1 技术路线选型对比（默认决策声明）

| 候选方案 | 架构组成 | 优势 | 劣势 / 权衡 | 结论 |
| :--- | :--- | :--- | :--- | :--- |
| **方案 A（推荐采用）** | **Tauri v2 (React + TS)** 作为 L4 桌面壳 + **Python (FastAPI) Sidecar** 作为 L2/L3 引擎 + **SQLite** | 界面现代美观（半自定义报告配置体验极佳）；原生复用 Python 强大的 Excel/Docx/PDF 及现有 MSDS/TDS 脚本生态；天然物理隔离 L4 与 L3。 | 打包时需将 Python Sidecar 经 PyInstaller 打包为独立二进制随 Tauri 分发（总包约 45–80MB）。 | **选中** |
| **方案 B** | PySide6 (Qt) + Python 单体 + PyInstaller | 纯单语言栈，无 IPC 通信开销。 | 复杂表单、报告可视化预览与现代 UI 定制开发成本较高。 | 备选 |
| **方案 C** | Electron + Node.js | 前端生态成熟。 | 安装包体积大（150MB+）、内存占用高，且处理复杂化学 Excel/Word 生态弱于 Python。 | 淘汰 |

### 2.2 L0–L4 五层架构全景与依赖方向约束

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ L0 规范与治理层 (Governance & Contracts)                                     │
│   OpenAPI/IPC 契约校验 | import-linter (阻断 L2→L3/L4) | MechAudit 硬编码门禁  │
└──────────────┬────────────────────────┬────────────────────────┬─────────────┘
               ▼                        ▼                        ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ L4 接入与交互表现层 (Tauri v2 Desktop Shell · 最薄外壳)                       │
│   [React + TS 前端视图]：项目管理 | 配方导入 | 合规看板 | 报告配置 | MSDS/TDS  │
│   [Rust Tauri Host]：窗口生命周期 | 系统文件对话框 | Sidecar 进程托管 | 安全IPC │
│   ▲ 绝对红线：严禁在前端或 Rust 壳内编写任何法规判定、组别排除或文档拼装逻辑    │
└───────────────────────────────────────┬──────────────────────────────────────┘
                                        ▼ (Localhost HTTP / Tauri IPC)
┌──────────────────────────────────────────────────────────────────────────────┐
│ L3 业务领域执行层 (Python FastAPI · DDD 限界上下文 + ACL 防腐层)              │
│  ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────────────────┐  │
│  │ 配方与CAS导入域  │ │ 法规合规识别域   │ │ 半自定义报告装配域           │  │
│  │ + 脏文件ACL防腐层│ │ (组别/单质推理)  │ │ (积木块组合/脱敏/条件渲染)   │  │
│  └──────────────────┘ └──────────────────┘ └──────────────────────────────┘  │
│  ┌───────────────────────────────────────┐ ┌──────────────────────────────┐  │
│  │ MSDS / TDS 标准化工作流适配域         │ │ 第三方开放 API 聚合域 + ACL  │  │
│  │ (本地脚本 / 远程API 统一适配器)       │ │ (限流/TTL缓存/离线降级/清洗) │  │
│  └───────────────────────────────────────┘ └──────────────────────────────┘  │
└──────────────┬────────────────────────────────────────┬──────────────────────┘
               │ (仅调用 L2 纯通用原语)                  │ (读写 L1 业务资产/DB)
               ▼                                        │
┌──────────────────────────────────────────────┐        │
│ L2 通用领域核心层 (Universal Core · 零业务词) │        │
│  [通用规则求值引擎] [集合反向排除原语]        │        │
│  [通用模板渲染原语] [DAG/状态机工作流原语]    │        │
│  [协议不变量白名单：CAS 校验位算法]           │        │
│  ▲ 严禁出现"水性""REACH""MSDS"等任何行业词汇  │        │
└──────────────┬───────────────────────────────┘        │
               ▼ (仅调用底层通用 I/O)                   ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ L1 基础设施与可插拔资产层 (物理隔离双轨)                                     │
│  [轨① 通用底层 I/O 内核]          │ [轨② 可插拔业务资产 / 持久化存储]        │
│  openpyxl / docxtpl / pdfplumber  │ SQLite 业务库 (项目/法规/缓存)           │
│  httpx / sqlite3 / 文件系统驱动   │ Pluggable Schemas: 法规库/组别库/模板库  │
└──────────────────────────────────────────────────────────────────────────────┘
```

* **单向依赖铁律**：仅允许 `L4 → L3/L2`、`L3 → L2`、`L3 → L1(全轨)`、`L2 → L1(仅轨①通用 I/O)`；**严禁** `L2 → L3/L4` 及 `L2 → L1(轨②业务资产/DB)`。
* **变化吸收漏斗（Class A–D）**：
  * **Class A（实例/样本特异）**：新增项目、型号、客户抬头 → 停在 **L1 SQLite / 用户配置**。
  * **Class B（规则/映射/模板可变）**：更新 REACH SVHC 批次、新增国标、增补“不含物质组别”、调整报告母版 → 停在 **L1 Pluggable Schemas**，L2 源码零改动。
  * **Class C（边界脏输入兼容）**：供应商非标 Excel 合并单元格、全角 CAS 号、第三方 API 异构 JSON → 关进 **L3 ACL 防腐层**。
  * **Class D（通用原语缺失）**：新增复杂逻辑表达式或新模板条件语法 → 才允许演进 **L2 通用核心**。

### 2.3 全栈目录拓扑（Tauri v2 + Python Sidecar）

```text
waterborne-compliance-suite/
├── governance/                       # [L0] 规范与治理门禁
│   ├── importlinter.ini              # 静态依赖方向检查配置
│   └── contracts/                    # OpenAPI & IPC 契约定义
├── src-tauri/                        # [L4] Tauri v2 原生桌面壳 (Rust)
│   ├── Cargo.toml
│   ├── tauri.conf.json               # 窗口、CSP、Sidecar 与 NSIS 打包配置
│   ├── icons/                        # Windows .ico 及多分辨率图标
│   ├── binaries/                     # PyInstaller 编译后的 Python Sidecar 二进制
│   └── src/
│       ├── main.rs                   # 生命周期入口
│       └── lib.rs                    # IPC 命令与 Sidecar 托管
├── src/                              # [L4] 前端渲染层 (React + TypeScript + Vite)
│   ├── api/                          # Tauri IPC 与 Sidecar HTTP 客户端
│   ├── pages/                        # 项目管理 / 配方导入 / 合规识别 / 报告配置 / MSDS&TDS
│   └── components/                   # 纯展示与交互组件
├── backend/                          # Python 引擎 (打包为 Sidecar)
│   ├── core/                         # [L2] 通用领域核心层 (零业务词、零DB直连)
│   │   ├── rule_engine/              # 规则求值器与集合反向排除原语
│   │   ├── template_engine/          # 通用 Docx/PDF 变量插值与条件区块渲染
│   │   ├── workflow_engine/          # 通用 DAG 状态机调度原语
│   │   └── validators/               # CAS 校验位算法 (协议不变量白名单)
│   ├── domain/                       # [L3] 业务领域执行层 (DDD + ACL)
│   │   ├── project_ssot/             # 项目/型号/配方版本管理上下文
│   │   ├── formula_ingestion/        # 配方导入上下文 + acl/ (脏文件清洗)
│   │   ├── compliance/               # 水性材料法规识别与不含物质推理上下文
│   │   ├── report_assembly/          # 半自定义报告装配上下文
│   │   ├── external_api/             # 第三方开放API聚合上下文 + acl/
│   │   └── workflows/                # msds_workflow/ 与 tds_workflow/ 适配域
│   ├── infra/                        # [L1] 基础设施与可插拔资产层
│   │   ├── io/                       # [轨①] 通用 Excel/Word/PDF/HTTP/SQLite 驱动
│   │   ├── db/                       # [轨②] SQLite 迁移脚本与仓储实现
│   │   └── schemas/                  # [轨②] 可插拔法规 JSON / 物质组别 / Word 母版
│   └── main.py                       # FastAPI 本地服务入口 (随机空闲端口绑定)
└── tests/                            # 单元测试、L2 异构盲测夹具与集成测试
```

---

## 3. 数据模型与 L1 可插拔 Schema 设计

### 3.1 核心 SQLite 数据库实体（DDL 概要）

```sql
-- 1. 项目与产品型号 (SSOT 主干)
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    customer_name TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE product_models (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    model_code TEXT NOT NULL,
    product_type TEXT, -- 如：水性丙烯酸树脂、水性聚氨酯分散体
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 2. 配方版本与 CAS 明细
CREATE TABLE formula_versions (
    id TEXT PRIMARY KEY,
    model_id TEXT NOT NULL REFERENCES product_models(id) ON DELETE CASCADE,
    version_tag TEXT NOT NULL,
    source_type TEXT NOT NULL, -- MANUAL / EXCEL / DOCX / PDF
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE formula_substances (
    id TEXT PRIMARY KEY,
    formula_id TEXT NOT NULL REFERENCES formula_versions(id) ON DELETE CASCADE,
    cas_no TEXT NOT NULL,
    chemical_name TEXT,
    concentration_pct REAL,    -- NULL 表示 UNSET (未提供含量，仅做存在性判定)
    validation_status TEXT NOT NULL -- VALID / INVALID_CHECKSUM / MANUAL_OVERRIDE
);

-- 3. 本地法规库与物质组别映射 (由 L1 Schema 导入/热更新)
CREATE TABLE regulations (
    id TEXT PRIMARY KEY,
    code TEXT NOT NULL UNIQUE, -- 如 GB_33372_2020, EU_REACH_SVHC
    name_zh TEXT NOT NULL,
    name_en TEXT,
    region TEXT,
    version TEXT NOT NULL,
    effective_date TEXT
);

CREATE TABLE substance_groups (
    id TEXT PRIMARY KEY,
    group_code TEXT NOT NULL UNIQUE, -- 如 GRP_APEO, GRP_HEAVY_METALS, GRP_PHTHALATES
    name_zh TEXT NOT NULL,
    name_en TEXT,
    category_type TEXT NOT NULL      -- GROUP (组别) / ELEMENT (单质)
);

CREATE TABLE regulation_rules (
    id TEXT PRIMARY KEY,
    regulation_id TEXT NOT NULL REFERENCES regulations(id),
    group_id TEXT REFERENCES substance_groups(id),
    cas_no TEXT NOT NULL,
    threshold_ppm REAL,              -- NULL 表示禁用/零添加
    operator TEXT NOT NULL           -- NOT_PRESENT / LTE / LT
);

-- 4. 第三方开放 API 本地缓存
CREATE TABLE api_cache (
    cache_key TEXT PRIMARY KEY,      -- provider:cas_no
    payload_json TEXT NOT NULL,
    fetched_at DATETIME NOT NULL,
    expires_at DATETIME NOT NULL
);
```

### 3.2 L1 可插拔配置 Schema 示例

#### ① 法规与“不含物质组别”规则 Schema（`infra/schemas/regulations/rohs_2.0.json`）
```json
{
  "regulation_code": "EU_ROHS_2_0",
  "name_zh": "欧盟 RoHS 2.0 指令 (2011/65/EU & (EU) 2015/863)",
  "version": "2026.1",
  "default_absent_declaration_groups": [
    {
      "group_code": "GRP_ROHS_HEAVY_METALS",
      "label_zh": "受限重金属单质及化合物（铅 Pb、汞 Hg、镉 Cd、六价铬 Cr(VI)）",
      "category_type": "ELEMENT",
      "threshold_ppm": 1000,
      "cas_list": ["7439-92-1", "7439-97-6", "7440-43-9", "18540-29-9"]
    },
    {
      "group_code": "GRP_ROHS_PHTHALATES",
      "label_zh": "邻苯二甲酸酯类（DEHP、BBP、DBP、DIBP）",
      "category_type": "GROUP",
      "threshold_ppm": 1000,
      "cas_list": ["117-81-7", "85-68-7", "84-74-2", "84-69-5"]
    }
  ]
}
```

#### ② 半自定义报告配置 Schema（`infra/schemas/templates/report_config.schema.json`）
控制用户在 L4 界面可勾选的报告积木块：
* `selected_regulations`: 纳入报告的法规 ID 列表。
* `include_absent_details`: 布尔值，是否展开各法规下“不含物质（组别/单质）”明细表。
* `mask_formula_concentration`: 布尔值，是否隐藏具体配方比例（仅展示合规筛查结论，保护商业机密）。
* `language`: `"zh-CN" | "en-US" | "bilingual"`。
* `output_format`: `"docx" | "pdf" | "both"`。

### 3.3 显式缺失状态建模（禁止静默兜底）
系统中所有合规判定与字段缺失必须显式枚举，严禁将未知数据静默转为 `false` 或“合规”：
* `COMPLIANT`：所有配方 CAS 均明确通过该法规阈值或禁用清单校验。
* `NON_COMPLIANT`：至少一个 CAS 命中禁用清单或超过法规限值。
* `UNKNOWN_CONCENTRATION`：配方命中了带阈值的受限 CAS，但导入数据中 `concentration_pct` 为 `UNSET`，需人工补充含量后复判。
* `UNVERIFIED_CAS`：CAS 号在本地库与开放 API（或离线状态下）均无记录，需在报告中显式标注“未检出关联法规数据”。

---

## 4. 接口与通信契约 (Tauri IPC & Sidecar REST API)

### 4.1 桌面端安全 IPC 命令契约（Tauri v2 Rust `src-tauri/src/lib.rs`）

| IPC 命令名 | 入参签名 | 出参类型 | 职责与安全边界 |
| :--- | :--- | :--- | :--- |
| `get_sidecar_endpoint` | 无 | `Result<{ url: String, token: String }, String>` | 返回本地 Python Sidecar 动态端口及一次性鉴权 Token（防本机其他进程越权调用）。 |
| `pick_formula_files` | `filters: Vec<String>` | `Result<Vec<String>, String>` | 调用 Windows 原生文件选择器（限制 `.xlsx`, `.csv`, `.docx`, `.pdf`）。 |
| `open_output_folder` | `path: String` | `Result<(), String>` | 安全校验路径在用户导出目录内后，调用系统资源管理器打开报告/MSDS/TDS 所在目录。 |

### 4.2 本地 Sidecar REST API 契约（FastAPI）

所有请求 Header 须携带 `X-Local-Token: <token>`：

| 模块 | 方法与路径 | 核心入参 | 核心出参 |
| :--- | :--- | :--- | :--- |
| **项目管理** | `POST /api/v1/projects/{pid}/models` | `{ model_code, product_type }` | `{ model_id, created_at }` |
| **配方导入 ACL** | `POST /api/v1/formulas/parse` | `multipart/form-data` (文件) 或 `{ raw_text }` | `{ parsed_items: [{ cas_no, name, pct, status }], warnings: [] }` |
| **法规识别** | `POST /api/v1/compliance/evaluate` | `{ formula_id, regulation_codes: [], use_external_api: bool }` | `{ results: [{ reg_code, status, hit_cas: [], absent_groups: [], unverified_cas: [] }] }` |
| **报告输出** | `POST /api/v1/reports/generate` | `{ evaluation_id, template_id, options: ReportConfig }` | `{ docx_path, pdf_path, generated_at }` |
| **MSDS/TDS 工作流** | `POST /api/v1/workflows/{type}/run` | `{ model_id, formula_id, evaluation_id?, overrides: {} }` | `{ run_id, status, output_files: [] }` |

---

## 5. 非功能、安全与桌面 EXE 工程规范

### 5.1 安全与 Fail-Closed 边界
1. **最小特权（`asInvoker`）**：Windows 清单严格采用 `asInvoker`，禁止请求管理员权限；所有用户数据与 SQLite 库存储于 `%APPDATA%\WaterborneComplianceSuite\`。
2. **边界解析（Parse, don't validate）**：所有外部 Excel/Word/PDF 与第三方 API 数据必须在 L3 ACL 层经 Pydantic 严格解析为强类型领域模型，校验位计算（$\text{Check Digit} = (\sum_{i=1}^{n} i \cdot d_i) \bmod 10$）失败的 CAS 号直接标记拦截，不进入 L2 引擎。
3. **离线优先与优雅降级**：第三方开放 API 调用必须设置超时（$\le 5\text{s}$）与本地 TTL 缓存；断网或 API 限流时自动降级为纯本地法规库，并在 UI 与报告页脚显式标注“离线模式 / 数据版本日期”。
4. **防主线程阻塞**：文档解析、批量 API 查询、Word/PDF 渲染及 MSDS/TDS 工作流全部在后台异步线程池执行，前端通过轮询或 SSE 展示进度条。

### 5.2 Windows `.exe` 编译与打包流水线（遵循 `desktop-exe-development`）
1. **打包 Python Sidecar**：
   ```bash
   pyinstaller --noconfirm --onefile --name="compliance-engine-x86_64-pc-windows-msvc" backend/main.py
   ```
   将产物置入 `src-tauri/binaries/`，在 `tauri.conf.json` 中配置 `bundle.externalBin`。
2. **构建 Tauri v2 桌面端与 NSIS 安装包**：
   ```bash
   npm run build
   npm run tauri build
   ```
   产出便携式 `.exe` 与一键安装包 `WaterborneComplianceSuite_1.0.0_x64-setup.exe`。
3. **打包自愈红线**：确保本机已安装 Visual Studio Build Tools (C++ 14.0+)；WebView2 采用 Evergreen Bootstrapper 策略兜底；本地资源预览统一使用 `convertFileSrc` 协议。

---

## 6. 全栈分阶段实施任务规划（L0 → L4 依赖顺序）

> 严格按照 `writing-plans` 的分层顺序推进，每个阶段均产出可独立测试的增量交付物。

### Phase 0（L0 治理与工程脚手架）
* **Task 0.1**：初始化 Monorepo 目录结构（`governance/`、`src-tauri/`、`src/`、`backend/`、`tests/`）。
* **Task 0.2**：配置 `governance/importlinter.ini`，硬性阻断 `backend.core` (L2) 反向导入 `backend.domain` (L3) 或 `backend.infra.db` (L1 轨②)，并接入 `pytest` 测试基座。

### Phase 1（L1 数据底座与可插拔资产）
* **Task 1.1**：实现 `backend/infra/db/` 的 SQLite 初始化与迁移脚本（覆盖 8 张核心表）。
* **Task 1.2**：实现 `backend/infra/io/` 通用底层读写驱动（Excel、Docx、PDF、HTTP 客户端）。
* **Task 1.3**：编写首批 3–5 套水性材料高频法规与物质组别可插拔 JSON Schema（如 GB 33372、REACH SVHC、RoHS 2.0、ZDHC MRSL 常见组别）及默认报告 `.docx` 母版。

### Phase 2（L2 通用领域核心层 · 零业务词）
* **Task 2.1**：实现 CAS 号格式与校验位原语（`backend/core/validators/cas.py`）及单元测试。
* **Task 2.2**：实现通用规则求值引擎与**集合反向排除原语**（输入样本集合 + 规则集 → 输出正向命中列表 + 反向“不含组别/单质”列表 + 显式缺失状态）。
* **Task 2.3**：实现通用文档模板渲染原语（支持变量插值、条件区块显隐、动态表格生成）与通用 DAG 工作流状态机。

### Phase 3（L3 业务领域执行层与 ACL 防腐层）
* **Task 3.1**：实现项目/型号/配方版本 SSOT 服务。
* **Task 3.2**：实现多源配方导入与脏文件 ACL（表头别名映射、合并单元格展开、全角转半角、正则提取 CAS 与含量）。
* **Task 3.3**：实现双源法规识别服务与第三方开放 API ACL（含限流、TTL 缓存、断网降级）。
* **Task 3.4**：实现半自定义报告装配服务（支持勾选法规、展开不含物质明细、比例脱敏、导出 `.docx`/`.pdf`）。
* **Task 3.5**：实现 MSDS 与 TDS 标准化工作流适配器，打通与项目/型号、CAS 及合规结论的自动数据联动。

### Phase 4（L4 桌面交互壳与 `.exe` 打包交付）
* **Task 4.1**：搭建 Tauri v2 Rust Host，实现 Sidecar 自动拉起/退出清理、随机端口与 Token 鉴权、原生文件选择器 IPC。
* **Task 4.2**：开发 React + TypeScript 前端核心页面（项目工作台、配方导入与异常 CAS 交互修正台、合规结果与不含物质看板、半自定义报告配置器、MSDS/TDS 工作流入口）。
* **Task 4.3**：执行 PyInstaller + Tauri v2 联合构建，输出 `.exe` 与 NSIS 安装包，在干净 Windows 环境下完成离线/在线全链路验收测试。
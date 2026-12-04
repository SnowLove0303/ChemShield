# Design: 空白 Tauri v2 + Rust 桌面底座架构设计

## 1. 架构分层定位（L0–L4）
- **L0 治理层**：`AGENTS.md`、`openspec/`，约束依赖方向与防硬编码边界。
- **L4 交互壳**：`src-tauri/`（Tauri v2 Rust 宿主）与 `frontend/index.html`（纯空白渲染页，不含任何业务逻辑、按钮或说明性文本）。
- **L1 / L2 / L3**：本变更仅确立工程入口与 L0–L4 分层规范，不引入业务 Schema、业务规则或 ACL 逻辑，确保底座零耦合、零污染。

## 2. 三元分账与 Class A–D 边界（Axiom 84）
- **Engine Primitives (L2)**：本次不新增领域算法原语；仅依赖 Tauri v2 标准运行时原语构建桌面窗口容器。
- **Pluggable Schema (L1)**：本次暂不加载外部业务 Schema（预留后续按配置挂载）。
- **Sample Fixtures**：无业务样本夹具；以纯空白前端页面作为零内容验证载体。
- **Class 归属**：本次属于工程基础设施初始化（L4 空白壳 + L0 治理），不涉及 Class A/B/C 业务特化代码，严禁在 Rust 或前端代码中植入任何行业字面量。

## 3. 前置通用性四维论证（Axiom 85）
1. **情境剥离成立性**：Tauri v2 窗口宿主仅负责启动原生窗口并加载外部静态资源目录 `frontend/`，不含任何“水性材料”“法规”“CAS”等具体情境假设。
2. **不可外部化理由**：窗口生命周期管理与内嵌 WebView 资源绑定属于桌面容器运行时固有机制，必须由 L4 Rust 宿主代码承载。
3. **通用不变量声明**：容器始终以“配置驱动资源目录 + 空白默认入口”作为结构不变量，不绑定特定 UI 框架或业务页面。
4. **>= 2 正交场景验证**：
   - **正例**：加载当前纯空白 `frontend/index.html` 编译为独立 `.exe`，窗口呈现完全空白。
   - **异构替换例**：后续仅替换 `frontend/` 挂载资源（例如挂载任意合规看板或纯表单前端构建产物），无需修改 Rust 窗口启动原语即可运行。
   - **边界/反例**：若 `frontend/index.html` 误包含任何标题/说明文本或示例按钮，静态检查与源码审查直接判定不通过。

## 4. 双清单声明
- **拟变范围清单**：
  - `[L0]` `AGENTS.md`、`openspec/`（治理与规格基线）
  - `[L4]` `package.json`、`src-tauri/Cargo.toml`、`src-tauri/build.rs`、`src-tauri/tauri.conf.json`、`src-tauri/src/main.rs`、`src-tauri/src/lib.rs`、`src-tauri/icons/*`、`frontend/index.html`
- **保持现状承诺清单**：
  - `项目初期思路文件/定型.md` 与 `项目初期思路文件/code_artifact_1.md` 保持只读原文留存，不做修改。

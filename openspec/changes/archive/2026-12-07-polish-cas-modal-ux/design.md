## Context
- L4 交互重构范围严格限定在 `CasCheckView.tsx` 与 `tokens.css`。

## Design Decisions
1. **视口内安全拖拽**：在弹窗打开时维护 `dragOffset: { x: number; y: number }`（重开弹窗清零），仅在按住 `.cas-modal-header` 非交互区域（排除 `[data-no-drag]` / `<button>`）时启用 `window` `mousemove` / `mouseup` 监听，按窗口尺寸与弹窗实际 `getBoundingClientRect()` 将偏移夹紧在安全可视边距（≥ 16px）内。
2. **轻量信息层级**：移除 `.cas-modal-summary` 独立色带，改为在标题栏左侧主标题下方/右侧展示单行简洁副文案（如 `已选 2 / 2 部 · 待检 3 条 CAS`），使视线直接落入筛选与单列清单。
3. **搜索与单列呈现**：搜索框统一复用 `.reg-search-field`（或等效干净输入框，含清除按钮），过滤条件同时匹配 `name_zh`、`name_en`、`code`、`country_region`、`industry`；列表容器采用 `display: flex; flex-direction: column; gap: 6px;`，每项 `.cas-reg-option` 单行对齐，名称区 `white-space: nowrap; overflow: hidden; text-overflow: ellipsis;` 配合充足宽度避免折行。

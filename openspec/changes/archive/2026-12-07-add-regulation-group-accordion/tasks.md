## 1. 第二页管控清单按组别折叠与展开功能
- [x] 1.1 在 `src/components/RegulationDetailView.tsx` 实现纯数据驱动分组聚合函数 `groupRulesByCategory`、默认全折叠状态、`全部展开 / 全部收起` 与 `分组 / 平铺` 视图切换，以及激活筛选自动展开命中组别逻辑。
- [x] 1.2 在 `src/styles/tokens.css` 完善分组手风琴卡片、组头五态交互、组内展开表及小屏响应式样式（严格满足 UI-Slop 徽章/标签配额）。
- [x] 1.3 使用无头 Edge 渲染第二页分组折叠态与局部展开态截图人工核对，运行 `pnpm build`、`check-ui-slop.mjs`、`check-anti-hardcoding.mjs`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 与 `openspec validate --all --strict`。
- [x] 1.4 构建并自动关闭旧进程同步更新 `output/ChemShield.exe`，归档 OpenSpec 并提交 Git。

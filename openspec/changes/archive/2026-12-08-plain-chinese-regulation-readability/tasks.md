## 1. 建立确定性 L2 可读性门禁与全量清洗重修（`[ISSUE-07][ISSUE-08][ISSUE-09]`）
- [x] 1.1 编写 `scripts/check_pack_readability.py`（扫描全部 5 部法规 JSON 的 `profile`、`groups[].name_zh` 与 `rules[].scope`，强制拦截未翻英文、导表黑话、行号与生僻术语）
- [x] 1.2 全量改写 `bsbl.json`、`eu_reach_svhc.json`、`eu_reach_annex_xvii.json`、`eu_rohs.json`、`cn_rohs.json` 中不合规范的 `profile`、`groups[].name_zh` 与 `scope` 为普通人一看就懂的纯中文业务语言，确保 100% CAS/限值/规则模式不变、零 `duplicate rule key` 且通过 `check_pack_readability.py` 与 `regulation-pack.schema.json`

## 2. 入库、全套验证与 `v1.0.5` 发布上线
- [x] 2.1 重新生成并校验 LF 版 `schemas/manifest.json`，幂等导入全部 5 部法规至 `output/compliance.db` 并同步 `output/schemas/`，同步升级版本号至 `1.0.5`
- [x] 2.2 运行 `scripts/check_pack_readability.py`、`scripts/generate_manifest.py --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`pnpm build`、`check-ui-slop.mjs` 与带签名 `pnpm tauri build`
- [x] 2.3 归档 OpenSpec、`openspec validate --all --strict`，推送 `main` 并发布 `v1.0.5`，实测远端 HTTPS 资源与可读性零违规

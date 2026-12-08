## ADDED Requirements

### Requirement: 多行业标准高频法规扩展与可读性门禁合规
The regulation library MUST cleanly ingest and index the expanded L1 regulation pack families—covering German `AfPS GS 2019:01 PAK`, `EU POPs ((EU) 2019/1021)`, US `TSCA Section 6(h) PBT` & `California Prop 65` priority industrial chemicals, Chinese mandatory hazardous-substance standards (`GB 30981` / `GB 33372` / `GB 38507`), `ZDHC MRSL v3.1`, and `HSF-001`—using standardized `regulation-pack.schema.json` manifests, human-readable natural Chinese descriptions passing `check_pack_readability.py`, valid CAS check digits, and `manifest.json` integrity hashes without modifying L2 core evaluation logic.

#### Scenario: 批量导入扩展法规包并执行跨行业合规筛查
- **WHEN** 运行法规导入、清单完整性校验、可读性静态门禁以及全法规合规核查与动态国家/行业过滤
- **THEN** 全部新增法规包零核心改码通过 `regulation_pack_tests` 幂等导入、`generate_manifest.py --check` 与 `check_pack_readability.py`，并在桌面「法规库」与多法规勾选弹窗中按国家与行业动态呈现。

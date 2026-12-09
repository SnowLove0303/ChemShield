# Design: Structural Column-Block Transposition

- Pure L4 client-side preprocessing in `src/utils/casBatchParser.ts` before standard line/table parsing.
- Structural guard: triggers only when 2–6 tab-delimited blocks contain >= 2 CAS lines in one block and >= 2 concentration lines in a distinct block, preventing any false positive on standard row-by-row tables.

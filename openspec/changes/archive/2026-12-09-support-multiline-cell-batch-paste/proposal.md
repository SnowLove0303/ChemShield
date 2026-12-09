# Proposal: Support Multiline-Cell / Column-Block Paste in Smart CAS Batch Parser

## Why
Copying SDS Section 3 tables from Word/PDF/Excel often produces a single tab-separated row where each cell contains multiple newline-delimited items (e.g., all names in block 1, all CAS/trade-secret markers in block 2, all concentrations in block 3). Line-first splitting breaks alignment between names, CAS numbers, and concentrations.

## What Changes
1. Add structural column-block detection and row-index transposition (`tryTransposeColumnBlocks`) in `src/utils/casBatchParser.ts`, handling both unquoted Word/PDF tab blocks and RFC-4180 quoted Excel multiline cells.
2. Add regression tests in `scripts/test_cas_batch_parser.mjs` covering unquoted SDS multiline paste (with `商业机密`), quoted Excel multiline paste, and normal tabular paste.

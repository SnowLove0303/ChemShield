# Proposal: Polymer CAS Catalog Backfill & Silent Backend Missing-CAS Ledger

## Why
1. Common generic polymer/resin CAS numbers (such as `9009-54-5` Polyurethane) are absent from China's IECSC 2013 list, causing blank Chinese names during formulation input.
2. There is no automated system ledger to capture valid CAS numbers that lack Chinese names during real user input, making catalog gap discovery manual.

## What Changes
1. Backfill common waterborne coating, polymer, resin, and additive CAS numbers (including `9009-54-5`) into `schemas/catalogs/iecsc_cas_catalog.tsv` and refresh `schemas/manifest.json`.
2. Add a system table `cas_missing_names` inside `cas_catalog.db` (`src-tauri/src/infra/db/catalog.rs`) that automatically, silently records valid CAS numbers missing a Chinese name during `lookup_cas_catalog_names` and compliance check runs (zero frontend UI or toast prompts), increments hit counts, stores optional material-note hints (never concentrations/formulas), and auto-marks entries `RESOLVED` when a Chinese name is later added via manual edit or catalog sync.
3. Ensure startup catalog seeding incrementally merges newly bundled catalog rows when the bundled TSV grows, without overwriting user `MANUAL` overrides.

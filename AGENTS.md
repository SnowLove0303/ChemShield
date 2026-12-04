# 通用级法律法规系统 Project Agent Rules (AGENTS.md)

> Auto-loaded by Antigravity and Codex. Follows **Ps-openspec** L0–L4 layering and root anti-hardcoding invariants (Axiom 84, 85, 94, 95) aligned with `项目初期思路文件/定型.md`.

## 1. L0–L4 Architecture & Directory Boundaries
- **L0 (Protocol/Standard Invariants & Governance)**: `openspec/`, `governance/`, standard protocol codes, file magic numbers, and mathematical constants only (`Category 4`).
- **L1 (Pluggable Schema, Config & Persistence)**: `schemas/`, runtime configs, SQLite database & generic I/O drivers. All business rules, regulation lists, thresholds, and report templates MUST live in `L1`.
- **L2 (Generic Engine & Core Logic)**: Pure Rust algorithms, rule evaluators, CAS checksum primitives, and state machines (`core/`). **Strict prohibitions in L2**:
  - Zero business/instance literals or hardcoded regulation/product names.
  - Zero surface-feature heuristic guessing replacing `L1` policy.
  - Zero direct business database/schema imports (`L2` receives injected data/interfaces via IoC).
  - Zero cross-module function cloning (use SSOT APIs) and zero silent error swallowing.
- **L3 (ACL / Domain Execution)**: Domain workflows and adapters (`domain/`, `acl/`) normalizing dirty or legacy inputs before entering `L2`.
- **L4 (Interface / Presentation Shell)**: Tauri v2 desktop shell (`src-tauri/`, `src/`). Thin presentation & IPC wrapper only; zero regulatory judgment logic in UI.

## 2. Class A–D Source Mutation Red/Green Rules
- **Class A (Instance/Sample-Specific)** & **Class B (Variable Policy/Mapping/Regulation)**: 🔴 **FORBIDDEN** in `L2` core source; solve exclusively in `L1` Schema/Data/Config.
- **Class C (Boundary Dirty Input)**: 🟡 **ACL ONLY** (`L3`); never leak into `L2`.
- **Class D (Missing Universal Primitive / Engine Defect)**: 🟢 **ALLOWED** in `L2` only with zero business literals, Axiom 85 4-part universality proof, and >= 2 orthogonal variants.

## 3. File Governance & Verification
- Never store project deliverables, reports, scripts, or specs inside thread/brain directories (`Axiom 94`); place them in appropriate project directories (`openspec/`, `src-tauri/`, `src/`, `docs/`, `output/`).
- Run `Ps-openspec` Gate 1 and Gate 2 before any non-readonly mutation (`Axiom 91`).

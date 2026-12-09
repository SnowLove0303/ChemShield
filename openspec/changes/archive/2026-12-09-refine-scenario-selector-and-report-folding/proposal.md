# Proposal: Granular Audience Scenario Selector & Report Expand/Collapse Controls

## Why
1. The regulation picker modal's `销售对象` dropdown had only 2 coarse options and exposed two confusing standalone checkboxes (`接触皮肤`, `食品/儿童可入口`).
2. When inspecting a 23-regulation report in by-regulation mode, users need a single toggle button to expand/collapse all regulations plus a one-click helper to expand only regulations with controlled hits.

## What Changes
1. Replace the 2 standalone checkboxes + coarse `销售对象` dropdown in `CasCheckView.tsx` with a 6-option granular `适用对象` dropdown and canonical `产品领域` dropdown mapped cleanly to `ScenarioProfile`.
2. Add a single toggle button (`全部展开` / `全部折叠`) and a companion helper button (`仅展开受控项`) in the compliance report toolbar when viewing by regulation.

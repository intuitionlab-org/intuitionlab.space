# Agent Guidance

Before making architecture, platform, or cross-boundary changes, read:

1. [`ARCHITECTURE.md`](/workspace/ARCHITECTURE.md)
2. [`openspec/config.yaml`](/workspace/openspec/config.yaml)
3. the relevant active change under [`openspec/changes/`](/workspace/openspec/changes)

## Document Roles

- `ARCHITECTURE.md` is the highest-level, long-term architectural constraint.
- `openspec/config.yaml` provides persistent OpenSpec context under that architecture.
- active OpenSpec changes define the current design and implementation intent.

## Required Behavior

- Do not introduce proposals or implementation that conflict with `ARCHITECTURE.md` unless the conflict is made explicit and intentionally resolved.
- Treat exploratory or transitional code as non-authoritative unless it is reflected in `ARCHITECTURE.md` and OpenSpec artifacts.
- Treat anything under [`legacy/`](/workspace/legacy) as reference-only unless the task explicitly targets legacy assets.
- When a task changes long-term architecture, update `ARCHITECTURE.md` and the relevant OpenSpec artifacts together.
- When a task does not change long-term architecture, keep `ARCHITECTURE.md` stable and record the detail in OpenSpec only.

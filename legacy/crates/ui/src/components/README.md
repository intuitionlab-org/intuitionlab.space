# UI Component Taxonomy

This directory hosts shared UI components only.

If a component carries clear domain language such as `Acg*`, `Ddp*`, `Insight*`,
it should usually stay in `features/*/components` instead of entering this directory.

## Layers

### `primitives`

What it is:
A minimal visual unit that does not organize a page and does not express domain objects.

Problems it solves:
- Reusable small visual/state atoms
- Stable low-level display semantics

Problems it does not solve:
- Page composition
- Domain-specific object rendering
- Data shaping

Allowed dependencies:
- Foundation styles/tokens
- Other primitives only when strictly necessary

Current examples:
- `FactChip`
- `ServiceStatusChip`

Non-examples:
- `AcgConfigCard`
- `MetricCard`
- `ConsoleShell`

### `feedback`

What it is:
A shared component that expresses system feedback or state response.

Problems it solves:
- Success/error/info feedback
- Shared empty/loading/confirmation patterns as they appear

Problems it does not solve:
- Domain workflows
- Page layout
- Business actions themselves

Allowed dependencies:
- `primitives`

Current examples:
- `FeedbackBanner`

Likely future examples:
- `EmptyState`
- `LoadingBlock`
- `ConfirmDialog`

### `shells`

What it is:
A page or workspace skeleton with stable slots.

Problems it solves:
- Shared page framing
- Shared header/action/tab layout
- Consistent top-level page structure

Problems it does not solve:
- Concrete object rendering
- Domain-specific page logic
- Data shaping

Allowed dependencies:
- `primitives`
- `feedback`

Current examples:
- `ConsoleShell`
- `ServiceMarketingShell`

Non-examples:
- `AcgConsoleShell`
- `DdpConsoleShell`

Those are feature-level compositions built on top of shared shells.

### `patterns`

What it is:
A stable cross-page UI pattern above primitives, but below feature-specific components.

Problems it solves:
- Repeated structural display patterns
- Repeated summary/panel/card composition
- Cross-page interaction shapes

Problems it does not solve:
- Service-specific object semantics
- Feature-local business actions

Allowed dependencies:
- `primitives`
- `feedback`
- `shells`

Current examples:
- `MetricCard`
- `ActionTile`
- `ActivityItem`
- `CapabilityCard`
- `ConsoleEntryCard`
- `GuidancePanel`
- `MarketingPanel`
- `NarrativeCard`
- `PathStep`
- `ServiceDirectoryCard`
- `ServicePulseCard`
- `WorkspaceHero`

Non-examples:
- `DdpIncidentForm`
- `ManagedAcgConfigCard`

Those belong to feature components because they express domain workflows or domain objects.

## Promotion Rules

Use this rule of thumb before moving something into shared components:

1. If it is used once, keep it in the feature.
2. If it appears twice with nearly the same structure, treat it as a candidate.
3. If it survives across multiple pages or service domains with stable props, move it into shared components.

## Dependency Rule

The dependency direction should remain:

- `primitives` -> nothing higher
- `feedback` -> `primitives`
- `shells` -> `primitives`, `feedback`
- `patterns` -> `primitives`, `feedback`, `shells`
- `features/*/components` -> shared components + feature-local shared code

Shared components must not depend on `features/*`.

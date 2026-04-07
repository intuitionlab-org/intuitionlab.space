# Current Implementation Kind Map

This note maps the current repository objects to the judgement discipline.

It does not say the current implementation is wrong.
It says the current implementation still mixes different item kinds in ways that matter for higher-level design.

## Reading Rule

Each row asks:

- what kind of thing is this in the current codebase
- what kind of thing it most likely should be treated as conceptually
- what is mixed into it that may deserve separation later

## Current Map

### `AcgUpstreamTarget`

Current file:

- `crates/core/src/entity/acg.rs`

Most likely kind:

- independent thing

Why:

- stable identity
- persists over time
- can be referenced by multiple entries

### `AcgConfig`

Current file:

- `crates/core/src/entity/acg.rs`

Most likely kind:

- independent thing with mixed-in applied-constraint facts

Why:

- it persists and has stable identity
- but it currently mixes:
  - entry identity
  - target linkage
  - trust posture
  - path-shaping posture
  - release state

This is one of the clearest mixed objects in the current implementation.

### `AcgConfigView`

Current file:

- `crates/core/src/entity/acg.rs`

Most likely kind:

- derived interpretation / assembled read model

Why:

- it is explicitly assembled
- it fuses multiple facts for presentation

It should not be mistaken for a first-class domain object.

### `DdpResource`

Current file:

- `crates/core/src/entity/ddp.rs`

Most likely kind:

- independent thing with mixed-in response-shaping facts

Why:

- it persists and has stable identity
- but fields like `response_profile` make it partly a thing and partly a shaping configuration

### `DdpEvent`

Current file:

- `crates/core/src/entity/ddp.rs`

Most likely kind:

- event

Why:

- it happens
- it is observed
- it records a runtime occurrence rather than a durable configured thing

### `DdpIncident`

Current file:

- `crates/core/src/entity/ddp.rs`

Most likely kind:

- derived event / triage object

Why:

- it is downstream of events
- it represents a later judgement or queueing step

It is not as primary as a durable thing, and not as raw as an event.

### `InsightPreview` / `InsightDetail`

Current file:

- `crates/core/src/entity/insights.rs`

Most likely kind:

- derived interpretation

Why:

- these are explanation objects
- they organize and present meaning, not raw endpoint-native fact

### `PlatformSummaryDto`

Current file:

- `crates/api/src/contracts.rs`

Most likely kind:

- derived interpretation / aggregated summary

Why:

- it is a presentation-oriented aggregate
- it should not be confused with an independent domain thing

## Main Current Mixing Problems

The current codebase most clearly mixes:

- thing + applied constraint
- event + downstream interpretation
- raw fact + assembled read model

This is not surprising for an MVP.
But it is exactly why higher-level concept work still feels blurry.

## Immediate Safe Conclusion

The repository already has useful implementation anchors.

But if we want cleaner concept boundaries later, the most likely future separations are:

- separate durable exposed things from attached control facts
- separate raw runtime events from triage/incident judgment
- separate assembled views from domain-native objects

That does not require immediate refactor.
It only means later refactors should follow item-kind boundaries, not just module boundaries.

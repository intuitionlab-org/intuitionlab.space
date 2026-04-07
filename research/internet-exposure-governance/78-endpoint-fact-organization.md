# Endpoint Fact Organization

This note organizes endpoint candidate facts into a provisional product-ready structure.

It intentionally does not jump to a higher-level platform abstraction.
It also does not claim that the buckets below are final concepts.

## Organizing Principle

Endpoint candidate facts should be grouped by product meaning, not by implementation module and not by raw telemetry source.

That means the first grouping should answer:

- what entry is this
- how is it exposed
- how is it controlled
- what contact and feedback exists around it

## Provisional Fact Buckets

### 1. Entry Identity

Contains:

- endpoint id
- host / domain
- route / path
- protocol
- upstream target

Question answered:

- what externally reachable entry are we talking about

### 2. Exposure Shape

Contains:

- method / interface shape
- path mode
- certificate / trust presentation
- response profile when relevant

Question answered:

- what exactly is being exposed to the outside

### 3. Control Posture

Contains:

- access restriction state
- auth gate state
- route policy state
- trust readiness state
- current release / disable posture

Question answered:

- what is currently enforcing or constraining this entry

### 4. Contact Profile

Contains:

- who is reaching it
- how often
- from where
- with what request pattern
- whether access was allowed or denied

Question answered:

- what contact behavior is occurring around the entry

### 5. Runtime Feedback

Contains:

- events
- suspicious activity
- incidents
- latest evidence summary

Question answered:

- what signal has accumulated around this entry

## What This Organization Gives Us

This structure is useful because it is:

- endpoint-grounded
- operationally meaningful
- compatible with both control and deception methods
- readable in UI without forcing premature platform-wide abstraction

## Mapping To Current Capability Areas

### ACG contributes most strongly to

- Entry Identity
- Exposure Shape
- Control Posture

### DDP contributes most strongly to

- Contact Profile
- Runtime Feedback
- parts of Exposure Shape where deceptive response is intentional

### Insights contributes most strongly to

- Runtime Feedback interpretation
- evidence summary views derived from endpoint facts

## Immediate Product Consequence

If we organize endpoint facts this way, the next implementation step should not be "add more modules".

It should be:

- center UI around these fact buckets
- center API summaries around these fact buckets
- treat current ACG / DDP objects as supporting fact producers

## Current Working Conclusion

Before any higher-level generalization, the endpoint layer is already rich enough to support a clear product structure.

The immediate design task is therefore:

- identify endpoint facts
- organize endpoint facts
- render endpoint facts coherently

That is enough for the next stage.

But this note should still be read together with:

- `79-concept-judgement-discipline.md`
- `80-endpoint-candidate-analysis.md`

Those two notes explain why these buckets are provisional and what must still be proven before they become stable concepts.

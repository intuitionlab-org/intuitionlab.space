# Current-State Gap Map

This document compares the current implementation baseline with the target internet-exposure-governance model.

## Reading Guide

Each row answers:

- what the target model expects
- what the current implementation already supports
- what is still missing
- whether the missing part is primarily a definition/validation gap or an implementation gap

## Matrix

| Target area | Current support in repository | Main gap | Gap type |
| --- | --- | --- | --- |
| Product frame: internet exposure governance | Strong conceptual support in archived strategy artifacts and research workspace | Still unproven with real users | Definition / validation gap |
| Governance object: outward exposure entity | Partial support only; current implementation still centers ACG configs, upstreams, DDP resources and events as separate domain objects | No unified outward exposure entity in implementation or UI | Implementation gap |
| Core scenario: lifecycle governance | Partial support; current ACG flow has create/update/status transitions, and DDP has event/incident loops | No end-to-end object that binds purpose, owner, validation, runtime feedback and retirement | Both |
| Entry-type primary entity | Strong partial support through ACG host/upstream/path oriented objects and gateway-centric UI | Not yet expressed as a first-class governance entity with lifecycle and owner semantics | Both |
| Network / transport layer | Strong support through host, upstream, TLS-related fields, cert references and route/path mode | Not yet generalized under one outward exposure model | Implementation gap |
| Application exposure layer | Partial support through configs, upstreams, routes, DDP resource protocols and query contracts | No unified “exposed capability” structure attached to one governance object | Implementation gap |
| Content presentation layer | Partial support through web product runtime, summary hydration and shadcn-based front-end surfaces | No explicit modeling of outward-facing content profile as a governance concern | Implementation gap |
| Public data set layer | Weak support; current models expose DTOs and public pages, but there is no explicit “public data profile” treatment | Needs object-level treatment and likely user validation before implementation | Both |
| Responsibility / owner binding | Weak support; current implementation has no clear owner field on the main internet-facing objects | This is one of the most likely real product gaps | Both |
| Runtime feedback linkage | Moderate support through DDP events/incidents, summary hydration and query-state pages | Feedback is not linked to one coherent outward exposure object | Both |
| Restriction / retirement | Weak support; some status transitions exist, but no clear retirement discipline for internet-facing entities | Strong likely lifecycle gap | Both |

## Current Strengths

- We already have a formal HTTP/runtime split, which is a good platform base
- We already have query contracts, front-end runtime hydration and desktop-export compatibility
- We already have entry-oriented control primitives in ACG
- We already have a candidate high-signal feedback system in DDP

## Current Weaknesses

- No unified outward exposure entity
- No clear owner / purpose binding
- No retirement-first object discipline
- UI still reflects module objects more than governance objects

## Working Interpretation

The repository is no longer missing platform architecture.
It is now missing the product-facing governance object and lifecycle semantics that would convert existing control and signal capabilities into a true exposure-governance system.

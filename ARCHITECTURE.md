# Architecture

This document defines the repository's highest-level and longest-lived architectural constraints.

It is intentionally narrow:

- It defines the long-term platform structure.
- It defines stable layer responsibilities and dependency rules.
- It does not replace OpenSpec change design.
- It should change rarely.

## Authority

When documents conflict, use this order:

1. `ARCHITECTURE.md`
2. `openspec/config.yaml`
3. active OpenSpec change artifacts
4. implementation details

## Long-Term Platform Shape

```text
+---------+       packages        +----------------------+
| desktop |---------------------->| web                  |
| Tauri   |                       | Next.js + shadcn     |
+---------+                       +----------+-----------+
                                             |
                                             v
                                      +------+------+
                                      | api         |
                                      | shared      |
                                      | contract    |
                                      +------+------+
                                             |
                                             v
                                        +----+----+
                                        | core    |
                                        | system  |
                                        | body    |
                                        +---------+

api
  |
  v
+---------+
| axum    |
| HTTP    |
| carrier |
+---------+

+---------+-------> core
| ffi     +-------> api/axum (when service exposure is needed)
| host    |
| adapter |
+---------+
```

## Layer Responsibilities

### `core`

`core` is the system body.

It owns:

- domain entities
- use cases
- rules and state transitions
- query models
- runtime state

It does not own:

- HTTP transport
- product UI
- host ABI

### `api`

`api` is the shared service contract.

It owns:

- request and response semantics
- DTOs and envelopes
- stable service-facing behavior shared by delivery surfaces

It does not own:

- core business rules
- UI composition
- host lifecycle control

### `axum`

`axum` is the formal HTTP carrier of `api`.

It owns:

- routing
- middleware
- extraction and response mapping
- HTTP service startup and transport concerns

`api` and `axum` are not the same thing:

- `api` is the contract
- `axum` is the formal HTTP realization of that contract

### `web`

`web` is the formal web delivery surface.

Committed stack:

- `Next.js`
- `shadcn`

It owns:

- formal product web pages
- formal product consoles
- SSR and streaming concerns
- web-facing UI composition

It must consume system capability through `api`, not by depending on `core` directly.

### `desktop`

`desktop` is the Tauri packaging/container layer around the formal `web` frontend.

Committed stack:

- `Tauri`

It owns:

- windows, packaging, local integration, native shell concerns
- packaging and container lifecycle around `web`

It is not a second product frontend boundary.

Its job is to package and host the formal `web` frontend for desktop distribution.

### `ffi`

`ffi` is the host adapter boundary.

It is not:

- another backend
- another product surface
- a replacement for the shared service contract

It may expose two kinds of capability:

1. service capability through `api/axum`
2. local host-oriented capability adapted directly from `core`

This means `ffi` may:

- start or expose shared services for a host when needed
- adapt local operations that should not be forced through HTTP

## Dependency Rules

The intended dependency directions are:

```text
web ------> api ------> core
desktop --> web ------> api ------> core
ffi ------> core
ffi ------> api/axum (when service exposure is needed)
```

The following directions are not part of the long-term architecture:

```text
web ------> core
desktop --> api (as an independent boundary)
desktop --> core
ffi ------> web
ffi ------> desktop
```

## Change Discipline

Use this document for stable architectural constraints only.

Use OpenSpec for:

- change proposals
- design details
- task breakdown
- spec deltas
- implementation rollout

If a change affects long-term structure, the OpenSpec change must be aligned with this document. If the long-term structure itself changes, update this document deliberately and sparingly.

## Transitional Implementations

The repository may contain exploratory or transitional implementations. They do not redefine the long-term architecture unless this document is updated.

In this repository, retired or non-authoritative assets should live under [`legacy/`](/workspace/legacy).

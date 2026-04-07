# IntuitionLab

IntuitionLab 现在以这条正式主线运行：

```text
desktop(tauri packaging) -> web(next.js + shadcn) -> api -> core
ffi --------------------> core
ffi --------------------> http(axum) when service exposure is needed
```

长期约束见 [ARCHITECTURE.md](/workspace/ARCHITECTURE.md)。

## Repository Shape

```text
crates/
  core/    # system body
  api/     # shared service contract
  http/    # formal axum carrier
  ffi/     # host adapter boundary

web/       # Next.js + shadcn formal product frontend
desktop/   # Tauri packaging shell around web
legacy/    # retired Dioxus UI, old design/prototype assets, and legacy examples
```

已退出正式主线的资产已集中到 [`legacy/`](/workspace/legacy)。

## Run

Rust API:

```bash
cargo run -p intuitionlab-http
npm run dev:api:lowmem
```

API build:

```bash
npm run build:api
npm run build:api:lowmem
```

Formal HTTP integration test:

```bash
npm run test:http
```

Node workspace install:

```bash
npm install
```

Web:

```bash
npm run dev:web
```

Desktop:

```bash
npm run check:desktop-prereqs
npm run dev:desktop
```

Root scripts:

```bash
npm run dev:platform
npm run doctor:platform
npm run check:platform
npm run dev:web
npm run dev:desktop
npm run build:web
npm run build:desktop
```

Environment variables:

- `HOST`, `PORT`, `DATA_DIR`, `RUST_LOG` for the formal HTTP runtime
- `API_BASE_URL` and `NEXT_PUBLIC_API_BASE_URL` for the Next.js frontend

Examples:

- [`/.env.example`](/workspace/.env.example)
- [`web/.env.example`](/workspace/web/.env.example)

Current formal web routes:

- `/`
- `/services`
- `/services/acg`
- `/services/ddp`
- `/services/insights`
- `/insights`
- `/robots.txt`
- `/sitemap.xml`
- `/console`
- `/console/acg`
- `/console/ddp`
- `/console/insights`

## Verification

Formal API smoke:

```bash
npm run smoke:api
npm run smoke:api:lowmem
```

This smoke flow now validates the formal `axum` API runtime rather than the old Dioxus fullstack runtime.

If you already have a fresh `target/debug/intuitionlab-http`, you can skip the build step:

```bash
npm run smoke:api:fast
```

If the formal API is already running elsewhere, validate that live instance directly:

```bash
SMOKE_BASE_URL=http://127.0.0.1:8080 npm run smoke:api:live
```

Desktop prerequisite check:

```bash
npm run check:desktop-prereqs
```

## Current blockers

- `desktop` still depends on Linux system libraries that are not installed in this container. Use `npm run check:desktop-prereqs` to see the exact missing packages.
- cold Rust builds are still dominated by `surrealdb-core`; on low-memory machines, prefer `npm run build:api:lowmem`, `npm run dev:api:lowmem`, and `npm run smoke:api:lowmem`

## Design Sources

- [ARCHITECTURE.md](/workspace/ARCHITECTURE.md)
- [openspec/config.yaml](/workspace/openspec/config.yaml)
- [openspec/specs/platform-delivery-architecture/spec.md](/workspace/openspec/specs/platform-delivery-architecture/spec.md)
- [openspec/specs/axum-api-runtime/spec.md](/workspace/openspec/specs/axum-api-runtime/spec.md)
- [openspec/specs/web-product-runtime/spec.md](/workspace/openspec/specs/web-product-runtime/spec.md)
- [openspec/specs/desktop-shell-runtime/spec.md](/workspace/openspec/specs/desktop-shell-runtime/spec.md)
- [openspec/specs/internet-exposure-governance/spec.md](/workspace/openspec/specs/internet-exposure-governance/spec.md)

## Research

Internet-exposure discovery workspace:

- [research/internet-exposure-governance/README.md](/workspace/research/internet-exposure-governance/README.md)
- [research/internet-exposure-governance/01-current-position-brief.md](/workspace/research/internet-exposure-governance/01-current-position-brief.md)
- [research/internet-exposure-governance/03-first-wave-sop.md](/workspace/research/internet-exposure-governance/03-first-wave-sop.md)
- [research/internet-exposure-governance/15-first-wave-tracker.md](/workspace/research/internet-exposure-governance/15-first-wave-tracker.md)
- [research/internet-exposure-governance/50-synthesis.md](/workspace/research/internet-exposure-governance/50-synthesis.md)

Research commands:

```bash
npm run research:doctor
npm run research:status
npm run research:focus
npm run research:next
npm run research:new:note -- <slug>
npm run research:check
npm run research:check:evidence
npm run research:check:note -- <path-to-note>
```

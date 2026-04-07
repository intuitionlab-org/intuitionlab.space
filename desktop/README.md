# Desktop Shell

This directory hosts the formal Tauri shell that reuses the Next.js `web/` runtime.

## Linux prerequisites

Tauri 2 on Linux requires native system libraries. In this container the current blocker is `glib-2.0`, which means the GTK / WebKitGTK development stack is not installed.

Quick check:

```bash
npm run check:desktop-prereqs
```

For Debian / Ubuntu, Tauri's official prerequisite page recommends:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

## Development flow

1. Run `npm install` at the repository root so both `web/` and `desktop/` workspaces are installed.
2. In this directory run `npm run dev`. Tauri executes the configured `beforeDevCommand`, starts the Next.js dev server in `../web`, then opens the shell against `http://127.0.0.1:3000`.

## Build flow

1. Run `npm run build` in this directory.
2. Tauri executes the configured `beforeBuildCommand`, which runs `NEXT_OUTPUT_MODE=export npm run build` in `../web`.
3. The static export is emitted under `web/out` and bundled via `src-tauri/tauri.conf.json` from `../../web/out`.

## Assumptions

- The `web/` project emits a desktop-compatible static export under `web/out` when `NEXT_OUTPUT_MODE=export` is set.
- Desktop windows rely on the shared `web` UI; no additional storefront is implemented here.

#!/usr/bin/env bash
set -euo pipefail

required_pkgs=(
  "glib-2.0"
  "gobject-2.0"
  "gtk+-3.0"
  "webkit2gtk-4.1"
)

missing=()

for pkg in "${required_pkgs[@]}"; do
  if ! pkg-config --exists "$pkg"; then
    missing+=("$pkg")
  fi
done

if [[ ${#missing[@]} -gt 0 ]]; then
  echo "desktop prerequisites missing:" >&2
  printf '  - %s\n' "${missing[@]}" >&2
  echo >&2
  echo "For Debian/Ubuntu, install the Tauri Linux prerequisites:" >&2
  echo "  sudo apt update" >&2
  echo "  sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev" >&2
  exit 1
fi

echo "desktop prerequisites ok"

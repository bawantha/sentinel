#!/usr/bin/env bash
set -euo pipefail
SENTINEL_REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$SENTINEL_REPO_ROOT"
node scripts/cargo.mjs fmt --all --check
node scripts/cargo.mjs clippy --workspace --exclude sentinel-desktop --all-targets -- -D warnings
node scripts/cargo.mjs test --workspace --exclude sentinel-desktop
npm run lint
npm test
npm run build

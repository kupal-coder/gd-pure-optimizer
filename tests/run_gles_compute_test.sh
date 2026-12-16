#!/usr/bin/env bash
# Requires EGL/GLES 3.1 compute support; not an Android or GD test.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
flags=(--edition 2021)
if [[ -n "${GPO_GLES_LIB_DIR:-}" ]]; then flags+=(-L "native=$GPO_GLES_LIB_DIR"); fi
for mode in debug release; do
    extra=()
    if [[ "$mode" == release ]]; then extra=(-O); fi
    rustc "${flags[@]}" "${extra[@]}" "$root/tests/gles_compute.rs" -o "$tmp/compute_$mode"
    "$tmp/compute_$mode"
done

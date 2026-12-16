#!/usr/bin/env bash
# Host policy and C ABI tests only; this does not replace Android/device testing.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export CARGO_TARGET_DIR="$tmp/cargo"

cargo test --offline --locked --manifest-path "$root/rust/Cargo.toml"
cargo test --offline --locked --release --manifest-path "$root/rust/Cargo.toml"
cargo build --offline --locked --release --manifest-path "$root/rust/Cargo.toml"

# This exercises the isolated GLES prototype with mocked GL, not a GPU driver.
for opt in debug release; do
    rust_flags=(--edition 2021 --test)
    if [[ "$opt" == release ]]; then rust_flags+=(-O); fi
    rustc "${rust_flags[@]}" "$root/tests/gles_probe.rs" -o "$tmp/gles_probe_$opt"
    "$tmp/gles_probe_$opt"
done

cxx="${CXX:-c++}"
flags=(-std=c++17 -Wall -Wextra -Werror -pedantic)
"$cxx" "${flags[@]}" "$root/tests/particle_policy.cpp" \
    "$CARGO_TARGET_DIR/release/libgpo_core.a" -ldl -lpthread -lm -o "$tmp/particle_policy"
"$tmp/particle_policy"
"$cxx" "${flags[@]}" "$root/tests/render_batch.cpp" \
    "$CARGO_TARGET_DIR/release/libgpo_core.a" -ldl -lpthread -lm -o "$tmp/render_batch"
"$tmp/render_batch"
"$cxx" "${flags[@]}" "$root/tests/batch_observation.cpp" \
    "$CARGO_TARGET_DIR/release/libgpo_core.a" -ldl -lpthread -lm -o "$tmp/batch_observation"
"$tmp/batch_observation"
for test in detail_override texture_cleanup glow_policy particle_render_policy quad_observation; do
    "$cxx" "${flags[@]}" "$root/tests/$test.cpp" -o "$tmp/$test"
    "$tmp/$test"
done
python3 "$root/tests/visibility_pipeline.py"
printf 'All host policy and C ABI tests passed.\n'

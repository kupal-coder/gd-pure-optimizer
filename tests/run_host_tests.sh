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

cxx="${CXX:-c++}"
flags=(-std=c++17 -Wall -Wextra -Werror -pedantic)
"$cxx" "${flags[@]}" "$root/tests/particle_policy.cpp" \
    "$CARGO_TARGET_DIR/release/libgpo_core.a" -ldl -lpthread -lm -o "$tmp/particle_policy"
"$tmp/particle_policy"
for test in detail_override texture_cleanup; do
    "$cxx" "${flags[@]}" "$root/tests/$test.cpp" -o "$tmp/$test"
    "$tmp/$test"
done
python3 "$root/tests/visibility_pipeline.py"
printf 'All host policy and C ABI tests passed.\n'

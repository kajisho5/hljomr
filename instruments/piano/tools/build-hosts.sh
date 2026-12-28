#!/bin/sh
set -eu
export RUSTC_WRAPPER=sccache
export RUSTFLAGS="${RUSTFLAGS:-} --cfg volund_windowless"
cargo build --manifest-path tools/Cargo.toml --locked --offline --release --bins

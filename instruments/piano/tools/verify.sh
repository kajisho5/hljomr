#!/bin/sh
# Run from instruments/piano. Use Cargo's artifact checks before the local cache.
set -eu
export RUSTC_WRAPPER=sccache
mkdir -p results
(
    cd nocturne-lab
    volund check --lang ja
    volund forge --no-window --lang ja
)
# A validator timeout must not hide the independent host results, or vice versa.
status=0
(cd nocturne-lab && volund temper --quick --lang ja --json) > results/quick.json || status=$?
cat results/quick.json
sh tools/build-hosts.sh
tools/target/release/check-clap
tools/target/release/check-vst
python3 tools/analyze.py
python3 tools/check_transitions.py
tools/target/release/check-clap --listen
python3 tools/check_listening.py
tools/target/release/check-clap --velocity
tools/target/release/check-vst --velocity
python3 tools/check_velocity.py
for velocity in 24 52 87 120; do
    tools/target/release/check-clap --register "$velocity"
done
python3 tools/check_register.py
cargo run --manifest-path physics/Cargo.toml --release --locked --offline --example coupled
python3 tools/check_coupled.py
exit "$status"

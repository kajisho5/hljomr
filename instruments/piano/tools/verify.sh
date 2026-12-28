#!/bin/sh
# Run from instruments/piano. Use Cargo's artifact checks before the local cache.
set -eu
export RUSTC_WRAPPER=sccache
mkdir -p results
(
    cd nocturne-lab
    volund check --lang ja
    volund forge --no-window --lang ja
    volund temper --quick --lang ja --json > ../results/quick.json || {
        cat ../results/quick.json
        exit 1
    }
    cat ../results/quick.json
)
sh tools/build-hosts.sh
tools/target/release/check-clap
tools/target/release/check-vst
python3 tools/analyze.py
python3 tools/check_transitions.py

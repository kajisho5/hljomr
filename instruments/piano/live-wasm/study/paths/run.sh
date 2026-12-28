#!/usr/bin/env bash
# Run in instruments/piano. Scratch files contain model signals only.
set -euo pipefail
export OPENBLAS_NUM_THREADS=1
u=live-wasm/study/paths
z=live-wasm/study/reduction
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ "$1" == paths ]];then
    cargo build --manifest-path physics/Cargo.toml --locked --release --features live,path-probe --example paths
    for v in 115 76 38;do
        physics/target/release/examples/paths "$v" >"$work/p$v" &
        workers+=("$!")
    done
    for job in "${workers[@]}";do wait "$job";done
    python "$u/decompose.py" "$work"
    exit
fi
: "${WASM:?Wasm SIMD128 release}" "${CAPSULE:?Private trial room tests/capsule.cjs}"
[[ "$1" == 900 || "$1" == 801 ]]
mask=0
if [[ "$1" == 900 ]];then mask=63; fi
for v in 115 76 38;do
    (
        notes=()
        for k in {21..108};do notes+=("$k/$v");done
        node "$u/render.cjs" "$WASM" 63 --801 --paths "$mask" "${notes[@]}" |
            node "$CAPSULE" duet close >"$work/mic$v"
    ) &
    workers+=("$!")
done
for job in "${workers[@]}";do wait "$job";done
cat "$work"/mic{115,76,38} >"$work/capture"
test "$(wc -c <"$work/capture")" -eq 121651200
python "$z/measure.py" mic "$work/capture" >"$work/mic.csv"
if [[ "$1" == 801 ]];then
    cmp "$z/mic801.csv" "$work/mic.csv"
else
    cmp "$u/mic900.csv" "$work/mic.csv"
fi
python "$u/tone.py" "$work/capture" "$work/mic.csv" >"$work/tone.csv"
cmp "$u/tone$1.csv" "$work/tone.csv"

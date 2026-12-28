#!/usr/bin/env bash
# Run from instruments/piano. Private audio is transient, output is numeric.
set -euo pipefail
: "${WASM:?Set WASM to the current release}"
: "${CAPSULE:?Set CAPSULE to the listening room tests/capsule.cjs}"
export OPENBLAS_NUM_THREADS=1
dir=live-wasm/study/reduction
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
models=(500 800)
if [ "${1:-}" = --801 ];then models=(801); fi
for model in "${models[@]}"; do
  mask=0
  flags=()
  if [ "$model" != 500 ];then mask=63; fi
  if [ "$model" = 801 ];then flags=(--801); fi
  keys=()
  for v in 115 76 38; do
    for k in {21..108}; do keys+=("$k/$v"); done
  done
  node "$dir/render.cjs" "$WASM" "$mask" "${flags[@]}" "${keys[@]}" >"$scratch/$model.raw"
  if [ "$model" != 801 ]; then python "$dir/measure.py" sum "$scratch/$model.raw" >"$scratch/sum$model.csv"; fi
  PYTHONPATH=live-wasm/study/projection python - "$scratch/$model" "$CAPSULE" <<'PY'
from field import capture, np, sys
path,host=sys.argv[1:]
src=np.memmap(path+'.raw','<f4','r',shape=(264,57600,3))
with open(path+'.mic','wb') as out:
    for i in range(0,len(src),22):
        capture(host,src[i:i+22],"close").tofile(out)
PY
  python "$dir/measure.py" mic "$scratch/$model.mic" >"$scratch/mic$model.csv"
done
if [ "${1:-}" != --801 ];then python "$dir/placements.py" "$CAPSULE" 500="$scratch/500.raw" 800="$scratch/800.raw" >"$scratch/placements.csv"; fi
for f in "$scratch"/*.csv; do diff -q "$dir/$(basename "$f")" "$f"; done

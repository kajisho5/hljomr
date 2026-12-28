#!/usr/bin/env bash
# Run from instruments/piano. Private audio is transient, output is numeric.
set -euo pipefail
: "${WASM:?Set WASM to the current release}"
: "${CAPSULE:?Set CAPSULE to the listening room tests/capsule.cjs}"
export OPENBLAS_NUM_THREADS=1
dir=live-wasm/study/reduction
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
for model in 500 800; do
  mask=0
  if [ "$model" = 800 ];then mask=63; fi
  keys=()
  for v in 115 76 38; do
    for k in {21..108}; do keys+=("$k/$v"); done
  done
  node "$dir/render.cjs" "$WASM" "$mask" "${keys[@]}" >"$scratch/$model.raw"
  python "$dir/measure.py" sum "$scratch/$model.raw" >"$scratch/sum$model.csv"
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
python "$dir/placements.py" "$CAPSULE" 500="$scratch/500.raw" 800="$scratch/800.raw" >"$scratch/placements.csv"
for f in "$scratch"/*.csv; do diff -q "$dir/$(basename "$f")" "$f"; done

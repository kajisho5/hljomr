"""Expand only matched files to private cache under their numeric ids."""

import json
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile

root, out, parser = map(Path, sys.argv[1:])
meta = json.loads(next(root.glob("*maestro-v3.0.0.json")).read_text())
names = {v: k for k, v in meta["midi_filename"].items()}
out.mkdir(exist_ok=True)
for f in root.glob("*.zip"):
    with ZipFile(f) as z:
        for n in z.namelist():
            if n in names:
                (out / (names[n] + ".mid")).write_bytes(z.read(n))
assert len(list(out.glob("*.mid"))) == 1161
subprocess.run(
    ["node", Path(__file__).with_name("extract.cjs"), parser, out], check=True
)

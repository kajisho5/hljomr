"""Compare the four isolated renders with the I-059 Linux measurements."""
import csv
import hashlib
import subprocess
from io import BytesIO
from pathlib import Path

out = BytesIO(subprocess.check_output([
    "cargo", "run", "--release", "--locked", "--offline",
    "--manifest-path", "shared/voices/Cargo.toml", "--", "probe",
]))
rows = list(csv.DictReader(Path("measurements.csv").read_text().splitlines()))
if len(rows) != 4:
    raise SystemExit("Expected four reference signals")
for row in rows:
    fields = out.readline().decode().split()
    signal = out.read(8 * int(row["rate"]))
    if fields[:2] != [row["slug"], row["code"]] or hashlib.sha256(signal).hexdigest() != row["pcm_sha256"]:
        raise SystemExit("PCM differs from the Linux render. Check toolchain, architecture and source.")
if out.read():
    raise SystemExit("Unexpected extra data")
print("All four renders match")

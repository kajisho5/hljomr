"""Build the offline EXP-PNO-1795 executable in a new directory."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

base = Path(__file__).resolve().parent
dest = Path(sys.argv[1]).resolve()
dest.mkdir(parents=True)
exe = dest / ("port.exe" if sys.platform == "win32" else "port")
text = (base.parent / "src/lib.rs").read_text(encoding="utf8")
assert text.count("pub mod trace;") == 1
# Use a private scratch copy. No changes to the original reference.
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp) / "model.rs"
    src.write_text(
        text.replace("pub mod trace;", "") + "\n" + (base / "port.rs").read_text(encoding="utf8"),
        encoding="utf8",
    )
    sp.run(["rustc", "-O", "--edition=2024", src, "-o", exe], check=True)

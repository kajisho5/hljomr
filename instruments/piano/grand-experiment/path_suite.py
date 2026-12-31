"""Batch recipe. Run from grand-experiment with Python, NumPy and SciPy."""

import os
import subprocess
import sys
from pathlib import Path

from path_study import bases, batch, extra, fit, other, vel

if __name__ == "__main__":
    exe = sys.argv[1]
    root = Path(sys.argv[2])
    root.mkdir(exist_ok=False)

    def run(name, *args):
        subprocess.run(
            [sys.executable, "-B", f"path_{name}.py", exe, *args], check=True
        )

    def group(stem, names, keys, levels, length, detail=False):
        batch(
            exe,
            root / stem,
            names,
            [(k, v) for v in levels for k in keys],
            length,
            detail,
            5,
        )

    group("base", ["Full"], fit + other, vel, 1680, True)
    group(
        "screen",
        [
            "Hard",
            "Soft",
            "Near",
            "Far",
            "Sharp",
            "Wide",
            "Felt",
            "Frame",
            "NoArm",
            "LowLoss",
            "LowCase",
        ],
        (60, 64, 67, 68, 69, 72),
        (76, 115),
        360,
    )
    run("cross", root)
    run("modal", root / "modes.csv")
    run("node", root / "node.csv")
    group("foot", ["Pin", "Pin24", "Tilt", "Mix", "Turn", "Blunt"], fit, (76, 115), 360)
    group("joint", ["Inset", "Outer", "Joint", "Angle", "Edge", "Tense"], fit, vel, 360)
    group("confirm", ["Inset", "Angle", "Tense"], fit + other, vel, 1680)
    group(
        "spread",
        ["Aligned", "Skew", "Slant", "Shift", "Fan", "Narrow"],
        fit + other,
        vel,
        360,
    )
    group(
        "layer", ["Blend", "Blend65", "FeltAngle", "FeltNarrow"], fit + other, vel, 360
    )
    group("fresh", ["Full", "Tense", "FeltNarrow"], extra, vel, 510)
    run("basis", root / "matrix")
    os.environ["GRAND_BASIS"] = str(root / "matrix")
    (root / "basis.csv").write_bytes((root / "matrix" / "basis.csv").read_bytes())
    group("matrixfit", bases, fit, (76,), 360)
    group("hybrid", ["B2_Angle", "BR_Tense", "BR_Angle"], fit + other, vel, 510)
    run("check", root / "check.csv")
    run("launch", root / "return.csv")
    run("force", root / "force.csv")
    run("force", root / "share.csv", "--share")
    run(
        "repeat",
        "-",
        "-",
        root / "felt.csv",
        "Blend",
        "Blend65",
        "FeltAngle",
        "FeltNarrow",
    )
    run("repeat", "-", "-", root / "grand.csv", "Full", "Inset", "Angle", "BR_Angle")
    # Use the existing reference rows. No audio or plug-in needed.
    import csv

    from impact import dump

    saved = Path(__file__).resolve().parent / "path_tables"
    (root / "extra-pt.csv").write_bytes((saved / "extra-pt.csv").read_bytes())
    (root / "pt.csv").write_bytes((saved / "pt.csv").read_bytes())

    def records(f):
        with f.open() as stream:
            return list(csv.DictReader(stream))

    dump(
        root / "repeat.csv",
        [r for r in records(saved / "repeat.csv") if r["model"] == "Pt"]
        + records(root / "grand.csv"),
    )
    from path_verify import verify

    verify(root, True)

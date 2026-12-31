"""Make per-instrument source deposits from the immutable I-067 tree."""
import csv
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
REV = "2c99ceba216f56f7b630cd520fa674821410dced"
DOI = "10.5281/zenodo.25823373"
URL = "https://github.com/kajisho5/hljomr/tree/" + REV
STUDY = "docs/disclosure/I-059/"
CATALOG = ROOT / "docs/disclosure/I-068/files.csv"


def snapshot():
    data = subprocess.check_output(["git", "archive", REV], cwd=ROOT)
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        return {f.name: tar.extractfile(f).read() for f in tar if f.isfile()}


def instrument(files, code, name, folder, plan, src):
    path = folder + src
    if code == "PNO":
        paths = (folder + "physics/",)
        cmd = "instruments/piano/physics/Cargo.toml --example felt"
        note = "The piano physics example compares eight pairs of strikes with different hammer felt losses."
        table = "felt.csv"
    elif code == "VLN":
        paths = (folder, "shared/bridge/")
        cmd = "instruments/violin/Cargo.toml --example listen"
        note = "The violin model includes the bridge and open strings. Measurements cover 372 bow strokes."
        table = "violin.csv"
    else:
        paths = ("shared/voices/src/", "shared/bridge/", "shared/voices/Cargo.", "shared/voices/build.rs")
        cmd = "shared/voices/Cargo.toml -- " + code
        table = "results.csv"
        rows = list(csv.DictReader(files[STUDY + table].decode().splitlines()))
        group = [r for r in rows if r["code"] == code]
        if len(group) != 4 or any("instruments/" + r["slug"] + "/" != folder for r in group):
            raise ValueError("Missing or mismatched measurements for " + code)
        ref = group[0]
        note = (f"The {name.lower()} uses the {ref['model']} model. Four reference renders at "
                f"MIDI {ref['midi']} cover different sample rates and playing strengths. "
                "The registry builds only this instrument.")
    included = {p: b for p, b in files.items() if p.startswith(paths + ("instruments/piano/licenses/third_party/",))
                or p in (path, folder + plan, "LICENSE", "NOTICE")}
    for p in (path, folder + plan, cmd.split()[0], "LICENSE", "NOTICE"):
        if p not in included:
            raise ValueError("Missing " + p)
    content = files[STUDY + table]
    if table == "results.csv":
        lines = content.splitlines(keepends=True)
        content = lines[0] + b"".join(r for r in lines[1:] if r.split(b",")[1] == code.encode())
        included["verify.py"] = (ROOT / "tools/zenodo_probe.py").read_bytes()
    included["measurements.csv"] = content
    included["README.md"] = f"""# HLJOMR · {name} ({code})

{note} This subset contains the Rust engine, model notes and measurements from {STUDY}{table}.
See the [collection](https://doi.org/{DOI}) for dependencies of other models, plugin research
and documentation links outside this subset. Source revision [{REV}]({URL}/{path}).

Run from the extracted directory with Rust 1.85 or later and FFmpeg at low volume.
The output is mono 48 kHz float32 little-endian PCM.

```sh
cargo run --release --locked --offline --manifest-path {cmd} | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

Where included, run `python3 verify.py` to compare the probe with four Linux reference renders.
""".encode()
    raw = io.BytesIO()
    with zipfile.ZipFile(raw, "w") as archive:
        for p in sorted(included):
            # Fixed headers and stored bytes keep upload checksums independent of OS and zlib.
            info = zipfile.ZipInfo(p, (2026, 12, 31, 5, 54, 52))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, included[p])
    meta = dict(title=f"HLJOMR — {name} ({code}), physical model", version="I-067",
                upload_type="software", license="apache-2.0", access_right="open",
                creators=[dict(name="Kajiyama, Shogo", affiliation="SEVENTHWELL")],
                description=f"{note} This Rust source distribution includes reference measurements and "
                            f"model notes for {name} ({code}). The parameters are experimental. "
                            f"Source revision {REV}.",
                keywords=["physical modeling", "musical acoustics", name, "Rust", "HLJOMR"],
                related_identifiers=[dict(identifier=DOI, relation="isPartOf", resource_type="software"),
                                     dict(identifier=URL + "/" + folder.rstrip("/"), relation="isDerivedFrom")])
    return meta, raw.getvalue()


def packages():
    files = snapshot()
    index = files["docs/disclosure/I-067/instruments.md"].decode()
    plans = files["instruments/README.md"].decode()
    result = {}
    for name, slug, plan, code in re.findall(
            r"^\| \[([^/]+) / .*?\]\(([\w-]+)/(\w+\.md)\) \| ([A-Z0-9]{3}) \|", plans, re.M):
        folder = "instruments/" + slug + "/"
        src = {"PNO": "physics/src/lib.rs", "VLN": "src/lib.rs"}.get(code, "voice.rs")
        if code in result or f"| {code} | [{name}](../../../{folder}{plan}) | [{folder}{src}]" not in index:
            raise ValueError("Inconsistent catalog entry " + code)
        result[code] = instrument(files, code, name, folder, plan, src)
    if len(result) != 100:
        raise ValueError("Expected 100 models")
    return dict(sorted(result.items()))


def inventory(items):
    out = io.StringIO()
    rows = csv.writer(out, lineterminator="\n")
    rows.writerow(["id", "title", "bytes", "zip_sha256", "metadata_sha256"])
    for code, (meta, data) in items.items():
        rows.writerow([code, meta["title"], len(data), hashlib.sha256(data).hexdigest(),
                       hashlib.sha256(json.dumps(meta, sort_keys=True).encode()).hexdigest()])
    return out.getvalue()


def checked():
    items = packages()
    if inventory(items) != CATALOG.read_text(encoding="utf-8"):
        raise ValueError("Packages do not match the reviewed inventory")
    return items


if __name__ == "__main__":
    if sys.argv[1:] == ["--inventory"]:
        sys.stdout.write(inventory(packages()))
    elif len(sys.argv) == 2:
        items = checked()
        directory = Path(sys.argv[1])
        directory.mkdir(exist_ok=True)
        for code, (meta, data) in items.items():
            (directory / (code + ".zip")).write_bytes(data)
            (directory / (code + ".json")).write_text(json.dumps(meta, indent=2) + "\n")
    else:
        raise SystemExit("Use --inventory or supply an output directory")

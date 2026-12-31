"""Generate stable instrument locators for a whole-repository Zenodo deposit."""
import csv
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT / "docs/disclosure/I-059"


def catalog():
    with (STUDY / "results.csv").open(encoding="utf-8") as f:
        measured = {(r["slug"], r["code"]) for r in csv.DictReader(f)}
    special = {("piano", "PNO"): ("physics/src/lib.rs", "felt.csv"),
               ("violin", "VLN"): ("src/lib.rs", "violin.csv")}
    directory = ROOT / "instruments"
    rows = {}
    for line in (directory / "README.md").read_text(encoding="utf-8").splitlines():
        if not line.startswith("| ["):
            continue
        name, slug, plan, code = re.match(
            r"\| \[([^/]+) / .*?\]\(([\w-]+)/(\w+\.md)\) \| ([A-Z0-9]{3}) \|", line
        ).groups()
        if code in rows or (slug, code) not in measured | special.keys():
            raise ValueError(f"Repeated ID or missing evidence for {code} / {slug}")
        folder = directory / slug
        source, data = special.get((slug, code), ("voice.rs", "results.csv"))
        if (slug, code) in measured and f'code: "{code}"' not in (folder / source).read_text():
            raise ValueError(f"Wrong voice for {code}")
        for path in (folder / source, folder / plan, STUDY / data):
            if not path.is_file():
                raise FileNotFoundError(path)
        rows[code] = (name, slug, plan, source, data)
    if len(rows) != 100 or {(v[1], k) for k, v in rows.items()} != measured | special.keys():
        raise ValueError("Expected 98 single-note models plus piano and violin")
    return rows


def main():
    print("""# Cite an instrument

Use the **version DOI of the collection you used**, followed by the ID and file path below. Each ID identifies one instrument inside the archive. The models share code and the archive preserves those dependencies. If you use a Git checkout, cite the full commit instead. For the released Nocturne Response 0.1.0 plugin, see the [piano citation](README.md).

Example for cello: *Shogo Kajiyama, HLJOMR, [collection version DOI or commit], VCL, instruments/cello/voice.rs*. The [shared engine](../../../shared/voices/src/) reads the parameters. In the [measurements](../I-059/results.csv), filter the code column by VCL. The piano samples cover a felt experiment and the violin samples cover bow strokes. These tables describe I-059.

| ID | Instrument and plan | Source in archive | Measurements |
| --- | --- | --- | --- |""")
    for code, (name, slug, plan, source, data) in sorted(catalog().items()):
        path = f"instruments/{slug}"
        print(f"| {code} | [{name}](../../../{path}/{plan}) | "
              f"[{path}/{source}](../../../{path}/{source}) | [{data}](../I-059/{data}) |")


if __name__ == "__main__":
    main()

"""Cross-check the archived I-067 source packages and the 100 public citations offline."""
import csv
import hashlib
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))
from zenodo_pack import DOI, REV, checked
from catalog import catalog


def verify():
    items = checked()
    instruments = catalog()
    bib = (HERE / "instruments.bib").read_text(encoding="utf-8").strip().split("\n\n")
    lines = (HERE / "README.md").read_text(encoding="utf-8").splitlines()
    with (HERE / "instruments.csv").open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    if len(rows) != 100 or len(bib) != 100 or [r["ID"] for r in rows] != sorted(items):
        raise ValueError("Expected each of the 100 instrument IDs exactly once")
    used = {DOI, "10.5281/zenodo.25822863", "10.5281/zenodo.25822864"}
    for r, entry in zip(rows, bib):
        code, doi = r["ID"], r["Individual DOI"]
        meta, data = items[code]
        name, slug, _, src, _ = instruments[code]
        source = f"https://github.com/kajisho5/hljomr/blob/{REV}/instruments/{slug}/{src}"
        link = "https://doi.org/" + doi
        line = f"| {code} | [{name}]({source}) | [{doi}]({link}) |"
        if not re.fullmatch(r"10\.5281/zenodo\.\d+", doi) or doi in used:
            raise ValueError("Invalid or repeated DOI for " + code)
        if (r["Collection DOI"] != DOI or r["ZIP SHA256"] != hashlib.sha256(data).hexdigest()
                or r["Source"] != source or r["Permanent link"] != link or r["Instrument"] != name
                or lines.count(line) != 1 or meta["title"] not in r["Citation"]
                or not r["Citation"].endswith(link) or meta["title"] not in entry
                or not entry.startswith("@misc{HLJOMR-" + code + ",")
                or "doi = {" + doi + "}" not in entry or "url = {" + link + "}" not in entry):
            raise ValueError("Inconsistent citation for " + code)
        used.add(doi)
    print("100 unique version citations match the reviewed I-067 packages")


if __name__ == "__main__":
    verify()

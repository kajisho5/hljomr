"""Validate design coverage, unique trials and traceability without network access."""
import csv
import re
from itertools import product
from pathlib import Path

from catalog import ROOT, catalog

STUDY = ROOT / "docs/disclosure/I-074"


def read_csv(path):
    with path.open(encoding="utf-8") as f:
        return list(csv.DictReader(f))


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def check_links(path):
    for link in re.findall(r"\]\(([^)]+)\)", path.read_text(encoding="utf-8")):
        if link.startswith("https://"):
            continue
        name, _, anchor = link.partition("#")
        target = (path.parent / name).resolve() if name else path
        require(target.is_relative_to(ROOT) and target.exists(), f"{path.name} broken link {link}")
        if anchor:
            headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), re.M)
            require(anchor in {x.lower().replace(" ", "-") for x in headings}, f"Missing #{anchor}")


def check():
    models = catalog()
    index = (STUDY / "README.md").read_text(encoding="utf-8")
    links = (ROOT / "instruments/README.md").read_text(encoding="utf-8")
    dois = {r["ID"]: r["Individual DOI"] for r in read_csv(STUDY.parent / "I-073/instruments.csv")}
    patents = read_csv(STUDY / "grants.csv")
    grants = {r["US_grant"] for r in patents}
    require(len(grants) == len(patents) == 19, "Grant list changed")
    for row in patents:
        require(row["US_grant"] in row["url"] and re.fullmatch("[a-f0-9]{64}", row["pdf_sha256"]),
                "Bad patent reference")
    singles = set(models) - {"PNO", "VLN"}
    data = read_csv(STUDY / "identity.csv")
    require(len(data) == 294 and {(r["code"], r["midi"]) for r in data} ==
            set(product(singles, ["48", "60", "72"])), "Incomplete comparison matrix")
    for r in data:
        require(r["nearest"] in singles - {r["code"]} and 0 <= float(r["absolute_cosine"]) < 1,
                f"Bad comparison {r}")
    sections = ("Proposed mechanism", "Controlled trial", "What would disprove the explanation?")
    seen = {s: set() for s in sections}
    for code, (name, slug, plan, src, _) in models.items():
        path = ROOT / "instruments" / slug / "DESIGN.en.md"
        text = path.read_text(encoding="utf-8")
        check_links(path)
        require(index.count(f"[{name} ({code})](../../../instruments/{slug}/DESIGN.en.md)") == 1
                and links.count(f"[Design]({slug}/DESIGN.en.md)") == 1, f"Bad catalog links for {code}")
        for marker in (f"**{code} · I-074", f"({plan})", f"({src})", "https://doi.org/" + dois[code],
                       "## Implemented baseline", "## Regression checks", "## Prior work to compare"):
            require(marker in text, f"{code} missing {marker}")
        cited = set(re.findall(r"prior-art.md#us(\d+)", text))
        require(len(cited) >= 2 and cited <= grants, f"Check claims for {code}")
        if code in singles:
            best = max((r for r in data if r["code"] == code), key=lambda r: float(r["absolute_cosine"]))
            require(f"({best['nearest']}) at MIDI {best['midi']} with absolute cosine {best['absolute_cosine']}" in text,
                    f"Check measured comparison for {code}")
        for section in sections:
            parts = text.split("## " + section + "\n\n")
            require(len(parts) == 2, f"Missing or repeated section for {code}")
            paragraph = " ".join(parts[1].split("\n\n")[0].casefold().split())
            require(paragraph and paragraph not in seen[section], f"Empty or copied {section} for {code}")
            seen[section].add(paragraph)
    for path in STUDY.glob("*.md"):
        check_links(path)
    print(f"{len(models)} designs, {len(grants)} grants and {len(data)} comparisons checked")


if __name__ == "__main__":
    check()

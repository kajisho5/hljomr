"""Check the implementation plans and optionally display one assignment."""
import argparse
import csv
import itertools
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from catalog import catalog
from check_designs import check_links, read_csv, require


def check():
    models = catalog()
    inputs = read_csv(HERE / "cases.csv")
    index = (HERE / "README.md").read_text()
    links = (ROOT / "instruments/README.md").read_text()
    reference = {r["code"]: r for r in read_csv(HERE.parent / "I-059/results.csv")
                 if r["rate"] == "48000" and r["touch"] == "0.72"}
    check_links(HERE / "README.md")
    check_links(HERE / "contract.md")
    require(len(inputs) == 642 and {r["code"] for r in inputs} == set(models),
            "Unexpected assignment coverage")
    order = list(dict.fromkeys(r["code"] for r in inputs))
    seen = set()
    for num, code in enumerate(order, 1):
        name, slug, _, src, result = models[code]
        path = ROOT / "instruments" / slug / "IMPLEMENTATION.md"
        check_links(path)
        page = path.read_text()
        batch = [r for r in inputs if r["code"] == code]
        first = batch[0]
        a, b = first["axis_a"], first["axis_b"]
        require(a != b and a and b, f"{code} axes")
        fields = [first[f"observable_{n}"] for n in (1, 2, 3)]
        require(len(set(fields)) == 3 and all(re.fullmatch(r"\w+", f) for f in fields),
                f"{code} observables")
        marker = f"| {num} | [{name} ({code})](../../../instruments/{slug}/IMPLEMENTATION.md) | "
        require(index.count(marker) == 1 and index.split(marker)[1].splitlines()[0].endswith(
            f" | {len(batch)} |"), f"{code} index")
        require(links.count(f"[Build]({slug}/IMPLEMENTATION.md)") == 1, f"{code} catalog")
        for s in [f"**{code} · I-075 · Proposed implementation {num}/100**", f"]({src})",
                  f"I-059/{result}", f"--instrument {code}", f"--example i075_{code.lower()}",
                  f"| Case | `{a}` | `{b}` |", ", ".join(f"`{x}`" for x in fields)]:
            require(s in page, f"{code} missing {s}")
        if code in reference:
            ref = reference[code]
            require(ref["pcm_sha256"] in page and f'start(48000, {ref["midi"]}, 0.72)' in page,
                    f"{code} reference mismatch")
        for label in ("State and update order", "Limiting-case test"):
            text = page.split(f"**{label}.** ")[1].split("\n")[0]
            require(text and text not in seen, f"{code} duplicated {label}")
            seen.add(text)
        xs = list(dict.fromkeys(r["value_a"] for r in batch))
        ys = list(dict.fromkeys(r["value_b"] for r in batch))
        require(len(xs) >= 2 and len(ys) >= 2 and all(xs + ys), f"{code} empty sweep")
        pairs = list(itertools.product(xs, ys))
        expected = []
        for i, (x, y) in enumerate(pairs, 1):
            case = f"{code}-{i:02d}"
            expected.append(f"| {case} | {x} | {y} |")
            require(i <= len(batch) and list(batch[i-1].values()) ==
                    [case, code, a, x, b, y, *fields], f"{case} inconsistent inputs")
        require(len(batch) == len(pairs) and expected ==
                [s for s in page.splitlines() if s.startswith("| ")][2:], f"{code} case table")
    return inputs


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--instrument", type=str.upper)
    code = parser.parse_args().instrument
    rows = check()
    if code:
        models = catalog()
        if code not in models:
            parser.error(f"unknown instrument {code}")
        print(f"instruments/{models[code][1]}/IMPLEMENTATION.md", file=sys.stderr)
        writer = csv.DictWriter(sys.stdout, fieldnames=rows[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(r for r in rows if r["code"] == code)
    else:
        print(f"100 plans and {len(rows)} primary inputs checked. No candidate DSP executed.")

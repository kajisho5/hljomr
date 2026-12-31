"""Rebuild the English I-058 finding aid from the cited Git objects."""
import csv
import json
import re
from collections import defaultdict

from disclosure import ROOT, git

FOLDER = ROOT / "docs/disclosure/I-058"
REPO = "https://github.com/kajisho5/hljomr"
VOICES = "shared/voices/src/"
ENGINES = {
    "bow": ("bow.rs", "L44-L81"),
    "pluck": ("struck.rs", "L3-L80"),
    **{s: ("pipe.rs", "L6-L109") for s in
       ("jet", "single-reed", "double-reed", "cylindrical-reed", "lip", "free-reed")},
    **{s: ("struck.rs", "L81-L172") for s in
       ("metal", "wood", "membrane", "plate", "rotor", "tine")},
}


def main():
    versions = {}
    for event in json.loads((FOLDER / "events.json").read_text()):
        number, sha, merge = event["id"], event["source"], event["merge"]
        if git("rev-parse", merge + "^2").decode().strip() != sha:
            raise SystemExit("Unexpected PR parent for " + number)
        path = f"docs/disclosure/{number}.sha256"
        table = git("show", f"{sha}:{path}")
        if table != git("show", f"{merge}:{path}"):
            raise SystemExit("Manifest changed during merge")
        versions[number] = sha, {row[66:] for row in table.decode().splitlines()}

    def link(title, path, study="I-056", lines=""):
        sha, files = versions[study]
        if path not in files:
            raise SystemExit(f"{path} absent from {study}")
        anchor = "#" + lines if lines else ""
        return f"[{title}]({REPO}/blob/{sha}/{path}{anchor})"

    def read(path, study="I-056"):
        return git("show", versions[study][0] + ":" + path).decode()

    def measurements(study, file, count):
        path = f"docs/disclosure/{study}/{file}.csv"
        rows = defaultdict(list)
        for line, row in enumerate(csv.DictReader(read(path, study).splitlines()), 2):
            rows[row["slug"]].append((line, row["code"], row["model"]))
        if len(rows) != 98:
            raise SystemExit("Expected 98 models")
        def entry(slug, code):
            group = rows[slug]
            first, _, model = group[0]
            if group != [(first + n, code, model) for n in range(count)]:
                raise SystemExit("Unexpected measurements for " + slug)
            return model, link(f"{count} rows", path, study, f"L{first}-L{first+count-1}")
        return entry

    before = measurements("I-055", "results", 4)
    after = measurements("I-056", "results", 4)
    extra = measurements("I-056", "extra", 3)
    catalog = re.findall(r"\[.+? / (.+?)\]\(([\w-]+)/(DESIGN.md|PLAN.md)\) \| ([A-Z]{3}) \|",
                         read("instruments/README.md"))
    if len({c[1] for c in catalog}) != 100 or len({c[3] for c in catalog}) != 100:
        raise SystemExit("Expected 100 distinct instruments")
    print("""# Find a method by instrument

[How these methods work](README.md) · [Publication events](events.json)

Choose a plan to see what was proposed in I-054. The code and settings show what was implemented by I-056. Each link opens a fixed revision. The last three columns compare two releases of the single-note models. For CSV files, the link fragment gives the inclusive line numbers including the header as line 1. Use the ID to search if the viewer hides line numbers.

The piano and violin have their own experiments. Their checks are separate from the 98-model comparison.

| Instrument | ID | Plan | I-056 method | Settings | I-055 reference | I-056 reference | I-056 additional |
| --- | --- | --- | --- | --- | --- | --- | --- |""")
    for name, slug, doc, code in sorted(catalog, key=lambda row: row[0].lower()):
        base = f"instruments/{slug}/"
        fields = [name, code, link("Plan", base + doc, "I-054")]
        if slug == "piano":
            path = base + "physics/src/lib.rs"
            fields += [link("Bridge coupling", path, lines="L574-L690"),
                       link("Keyboard", path, lines="L369-L438"), "—",
                       link("Two tests", path, lines="L881-L908"), "—"]
        elif slug == "violin":
            path = base + "src/lib.rs"
            fields += [link("Bow friction", path, lines="L226-L259"),
                       link("String and bow", path, lines="L152-L203"), "—",
                       link("372 strokes", base + "results.csv"), "—"]
        else:
            old, first = before(slug, code)
            model, revised = after(slug, code)
            other, additional = extra(slug, code)
            if old != model or model != other:
                raise SystemExit("Check the engine for " + slug)
            file, lines = ENGINES[model]
            fields += [link(model, VOICES + file, lines=lines),
                       link("Parameters", base + "voice.rs"), first, revised, additional]
        print("| " + " | ".join(fields) + " |")


if __name__ == "__main__":
    main()

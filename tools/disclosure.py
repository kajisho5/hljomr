"""Seal staged research inputs. Check new records without rewriting old ones."""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RECORD = re.compile(r"docs/disclosure/(I-[0-9]{3,})(?:/.*|\.sha256)$")
SCOPES = ("instruments/", "shared/", "docs/acoustics/", "ensembles/")
EXTRA = {"tools/check_designs.py", ".github/workflows/instrument-dois.yml", "tools/zenodo_register.py",
         "tools/zenodo_pack.py", "tools/zenodo_probe.py", "tools/test_zenodo.py",
         "CITATION.cff", ".zenodo.json", "tools/catalog.py", ".github/response-dmg.json",
         ".github/pack-response.py", ".github/response-mac.sh", ".github/verify-response-mac.py",
         ".github/workflows/piano.yml", ".github/workflows/response.yml",
         ".github/workflows/response-notarized.yml",
         "tools/disclosure.py", "tools/test_disclosure.py", "AGENTS.md", "LICENSE", "NOTICE",
         ".github/workflows/research.yml", "tools/evidence_index.py",
         "README.md", "README.ja.md", "README.en.md", "docs/PIANO-NOTES.ja.md",
         "docs/disclosure/README.md", "docs/disclosure/README.ja.md"}


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args])


def changed(base):
    # Include both sides of renames so renaming a record cannot bypass checks.
    return set(git("diff", "--cached", "--no-renames", "--name-only", "-z",
                   base, "--").decode().split("\0")) - {""}


def hash_files(scope, rev=""):
    """Read exact bytes from the index or a historical commit."""

    with subprocess.Popen(["git", "-C", str(ROOT), "cat-file", "--batch"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        rows = []
        for path in sorted(scope):
            if any(ch in path for ch in "\n\r\\"):
                raise SystemExit("Unsupported manifest path: " + repr(path))
            proc.stdin.write(f"{rev}:{path}\n".encode())
            proc.stdin.flush()
            header = proc.stdout.readline().split()
            if len(header) != 3:
                raise SystemExit("Missing file: " + path)
            _, typ, size = header
            if typ != b"blob":
                raise SystemExit("Not a file: " + path)
            data = proc.stdout.read(int(size))
            if proc.stdout.read(1) != b"\n":
                raise SystemExit("Incomplete Git object: " + path)
            rows.append(f"{hashlib.sha256(data).hexdigest()}  {path}\n")
        proc.stdin.close()
    if proc.returncode:
        raise SystemExit("git cat-file failed")
    return "".join(rows).encode()


def manifest(number):
    folder = f"docs/disclosure/{number}/"
    files = set(git("ls-files", "-z").decode().split("\0")) - {""}
    if folder + "README.md" not in files:
        raise SystemExit("Stage an experiment report under " + folder)
    scope = {p for p in files if p.startswith(SCOPES + (folder,)) or p in EXTRA}
    if not git("show", ":" + folder + "README.md").strip():
        raise SystemExit("Empty report for " + number)
    return hash_files(scope)


def seal(number):
    if not re.fullmatch(r"I-[0-9]{3,}", number):
        raise SystemExit("Expected an ID such as I-055")
    path = ROOT / "docs/disclosure" / (number + ".sha256")
    data = manifest(number)
    with path.open("xb") as f:
        f.write(data)
    print(f"Stage {path.relative_to(ROOT)} ({len(data.splitlines())} entries)")


def check(base):
    diff = changed(base)
    old = git("ls-tree", "--name-only", "-r", "-z", base,
              "--", "docs/disclosure").decode().split("\0")
    existing = {m[1] for p in old if (m := RECORD.fullmatch(p))}
    new = {m[1] for p in diff if (m := RECORD.fullmatch(p))}
    if new & existing:
        raise SystemExit("Published record is immutable: " + str(new & existing))
    research = {p for p in diff if p.startswith(SCOPES) or p in EXTRA}
    if research and not new:
        raise SystemExit("Add a new disclosure record for changed research")
    for number in sorted(new):
        path = f"docs/disclosure/{number}.sha256"
        if path not in diff or manifest(number) != git("show", ":" + path):
            raise SystemExit(f"Missing or stale manifest for {number}")
        print(f"{number} matches the staged research tree")


def audit(ref):
    """Check every publication at its first integration, including later revisions."""
    if git("rev-parse", "--is-shallow-repository").strip() != b"false":
        raise SystemExit("Full history required")
    head = git("rev-parse", "--verify", "--end-of-options", ref + "^{commit}").decode().strip()
    log = git("log", "--first-parent", "--diff-merges=first-parent", "--no-renames",
              "--reverse", "--format=@%H", "--name-status", "-z", head, "--",
              "docs/disclosure/I-*")
    fields = iter(log.decode().split("\0"))
    commits = {}
    for token in fields:
        if token.startswith("@"):
            rev = token[1:]
        elif token:
            path = next(fields)
            match = RECORD.fullmatch(path)
            if not match:
                continue
            number = match[1]
            if token.strip() != "A" or commits.setdefault(number, rev) != rev:
                raise SystemExit(f"Record changed after publication: {path} at {rev}")
    if not commits:
        raise SystemExit("No published records")
    records = []
    for number, rev in sorted(commits.items()):
        path = f"docs/disclosure/{number}.sha256"
        data = git("show", f"{rev}:{path}")
        paths = {row[66:] for row in data.decode().splitlines()}
        if number != "I-054" and f"docs/disclosure/{number}/README.md" not in paths:
            raise SystemExit("Missing study report in " + path)
        if not paths or hash_files(paths, rev) != data:
            raise SystemExit("Invalid historical manifest: " + path)
        records.append(dict(id=number, commit=rev, entries=len(paths),
                            manifest_sha256=hashlib.sha256(data).hexdigest()))
    print(json.dumps(dict(version=1, revision=head, records=records), indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    sub.add_parser("seal").add_argument("number")
    sub.add_parser("check").add_argument("--base", default="HEAD")
    sub.add_parser("audit").add_argument("--ref", default="HEAD")
    args = parser.parse_args()
    if args.action == "seal":
        seal(args.number)
    elif args.action == "audit":
        audit(args.ref)
    else:
        check(args.base)

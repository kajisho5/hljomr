"""Pack the native VOLUND output from a clean CI checkout, without publishing."""

import hashlib
import json
import os
from pathlib import Path
import platform
import runpy
import subprocess
import sys
import tempfile
import tomllib
import zipfile


def verify_report(path, required):
    report = json.loads(path.read_text("utf-8"))
    passed = {(row["format"], row["code"]) for row in report["results"] if row["state"] == "passed"}
    if not report["ok"] or required - passed:
        raise ValueError(f"Missing successful smoke tests in {path}: {required - passed}")


def main():
    root = Path(__file__).resolve().parents[1]
    piano = root / "instruments/piano"
    project = piano / "nocturne-response"
    plugin = tomllib.loads((project / "volund.toml").read_text("utf-8"))["plugin"]
    name, version = plugin["name"], plugin["version"]
    cargo = tomllib.loads((project / "Cargo.toml").read_text("utf-8"))
    updater = runpy.run_path(str(project / "updater/update.py"))
    if name != updater["NAME"] or not version == cargo["package"]["version"] == updater["VERSION"]:
        raise ValueError("Unexpected name or inconsistent product version")

    target, _, formats = updater["layout"](
        platform.system(), platform.machine(), Path.home(), os.environ.get("LOCALAPPDATA")
    )
    build = project / "build"
    verify_report(build / "temper-quick.json", {(fmt, code) for fmt in ("clap", "vst3")
                                                 for code in ("open", "S03", "S06")})
    if sys.platform == "darwin":
        verify_report(build / "temper/report.json", {("au", "F03")})
    bundles = {fmt: build / updater["filename"](fmt) for fmt in formats}
    binaries = [updater["binary"](target, fmt, bundle) for fmt, bundle in bundles.items()]
    for binary in binaries:
        if not binary.is_file() or not binary.stat().st_size:
            raise ValueError(f"Missing native plug-in binary at {binary}")

    dist = root / "dist"
    dist.mkdir(exist_ok=True)
    path = dist / f"Nocturne-Response-v{version}-{target}.zip"
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for bundle in bundles.values():
            for file in sorted(bundle.rglob("*")) if bundle.is_dir() else [bundle]:
                if file.is_file():
                    archive.write(file, file.relative_to(build))
        for doc in ("LICENSE", "NOTICE"):
            archive.write(root / doc, doc)
        for file in sorted((piano / "licenses").rglob("*")):
            if file.is_file():
                archive.write(file, file.relative_to(root))
        archive.write(sysroot / "share/doc/rust/COPYRIGHT-library.html", "rust-standard-library.html")
        for file in ("updater/update.py", "updater/README.md"):
            archive.write(project / file, file)
        if (project / "README.md").is_file():
            archive.write(project / "README.md", "README.md")
    with zipfile.ZipFile(path) as archive:
        if archive.testzip() is not None:
            raise ValueError("Corrupt ZIP")
        for binary in binaries:
            member = archive.getinfo(binary.relative_to(build).as_posix())
            if sys.platform != "win32" and not (member.external_attr >> 16) & 0o111:
                raise ValueError(f"Missing executable mode on {member.filename}")
    # Exercise the real updater's extraction path without installing or registering anything.
    data = path.read_bytes()
    with tempfile.TemporaryDirectory() as temporary:
        stage = Path(temporary)
        updater["unpack"](data, stage, formats)
        for bundle in bundles.values():
            if updater["fingerprint"](stage / bundle.name) != updater["fingerprint"](bundle):
                raise ValueError(f"Updater round-trip changed {bundle.name}")
    checksum = hashlib.sha256(data).hexdigest()
    line = f"{checksum}  {path.name}\n"
    path.with_suffix(".zip.sha256").write_text(line, encoding="ascii", newline="\n")
    print(line, end="")


if __name__ == "__main__":
    main()

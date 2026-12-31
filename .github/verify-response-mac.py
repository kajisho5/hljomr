"""Build an updater ZIP from the exact bundles on a verified research DMG."""
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import plistlib
import runpy
import subprocess
import sys
import tempfile
from unittest.mock import patch
import zipfile

PROJECT = Path(__file__).resolve().parents[1] / "instruments/piano/nocturne-response"
OLD_SHA = "e8e52d604656a0b91e2281b7da3d7a5c932f3e26ea226997be6b004871159480"
NAME = "Nocturne Response"
FORMATS = ("vst3", "clap", "au")
TARGET = "macos-universal"
DOCS = ("LICENSE", "NOTICE", "README.md", "rust-standard-library.html",
        "updater/README.md", "updater/update.py", "TEST-MAC.txt", "SOURCE.txt")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify_bundle(bundle, fmt, version):
    exe = bundle / "Contents/MacOS" / NAME
    info = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    check(info["CFBundleIdentifier"] == "com.seventh-well.nocturne-response." + fmt,
          "bundle ID mismatch")
    check(info["CFBundleExecutable"] == NAME and info["CFBundleVersion"] == version
          and info["CFBundleShortVersionString"] == version, "product metadata mismatch")
    subprocess.run(["lipo", exe, "-verify_arch", "x86_64", "arm64"], check=True)
    subprocess.run(["codesign", "--verify", "--deep", "--strict", "--all-architectures",
                    bundle], check=True)
    ident = subprocess.check_output(["codesign", "-dv", "--verbose=4", bundle],
                                    stderr=subprocess.STDOUT, text=True)
    check("Authority=Developer ID Application:" in ident and "Timestamp=" in ident
          and "runtime" in ident, "missing Developer ID, timestamp or runtime")
    team = next(s.split("=", 1)[1] for s in ident.splitlines() if s.startswith("TeamIdentifier="))
    check(len(team) == 10 and team.isalnum(), "team missing")
    print("Verified", fmt, version, "Developer ID, runtime, x86_64, arm64")
    return team


def package(mount, source, updater):
    check((mount / "SOURCE.txt").read_text().strip() == source, "DMG source mismatch")
    check((mount / "updater/update.py").read_bytes() == (PROJECT / "updater/update.py").read_bytes(),
          "updater changed")
    files = [mount / doc for doc in DOCS]
    licenses = mount / "instruments/piano/licenses"
    check((licenses / "LICENSE").is_file() and (licenses / "NOTICE").is_file(), "missing notices")
    files.extend(sorted(licenses.rglob("*")))
    hashes = {}
    teams = set()
    for fmt in FORMATS:
        bundle = mount / updater["filename"](fmt)
        hashes[fmt] = updater["fingerprint"](bundle)
        teams.add(verify_bundle(bundle, fmt, updater["VERSION"]))
        files.extend(sorted(bundle.rglob("*")))
    check(len(teams) == 1, "mixed signing teams")
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for file in files:
            updater["regular"](file)
            if file.is_file():
                archive.write(file, file.relative_to(mount).as_posix())
    return stream.getvalue(), hashes


def cycle(old, data, hashes, version, home):
    # Only release metadata and network transport are simulated. Old updater,
    # extracted plug-ins, filesystem transactions and signature checks are real.
    check(sys.platform == "darwin", "requires macOS")
    check(digest(old) == OLD_SHA, "unexpected 0.1.0 release")
    original = (PROJECT / "updater/update.py").read_bytes().replace(
        f'VERSION = "{version}"'.encode(), b'VERSION = "0.1.0"')
    check(zipfile.ZipFile(io.BytesIO(old)).read("updater/update.py") == original,
          "0.1.0 updater differs from the reviewed implementation")
    script = home / "old.py"
    script.write_bytes(original)
    u = runpy.run_path(str(script))
    manager = u["Manager"](*u["layout"]("Darwin", platform.machine(), home, None))
    name = f"Nocturne-Response-v{version}-{TARGET}.zip"
    tag = u["TAG"] + version
    url = f"https://github.com/{u['REPO']}/releases/download/{tag}/{name}"
    meta = [{"tag_name": tag, "draft": False, "prerelease": False, "assets": [
        {"name": name, "state": "uploaded", "size": len(data), "browser_download_url": url,
         "digest": "sha256:" + digest(data)}]}]

    def transport(address, limit):
        check(address in (u["API"], url), "unexpected URL")
        return data if address == url else json.dumps(meta).encode()

    with patch.dict(os.environ, HOME=str(home)), patch.dict(u["download"].__globals__,
                                                            fetch=transport):
        check(Path.home() == home, "home must be isolated")
        with u["exclusive"](manager.root):
            stage = home / "initial"
            stage.mkdir()
            u["unpack"](old, stage, FORMATS)
            first = manager.replace({}, FORMATS, "0.1.0", stage)
            first["enabled"] = True
            manager.save(first)
            new = manager.execute("scheduled")
            check(new["version"] == version and new["enabled"] and new["hashes"] == hashes,
                  "update changed contents")
            for fmt in FORMATS:
                verify_bundle(manager.dest(fmt), fmt, version)
                check(u["fingerprint"](manager.dest(fmt)) == hashes[fmt], "installed tree changed")
            back = manager.execute("rollback")
            check(back["version"] == "0.1.0" and not back["enabled"], "rollback failed")
            for fmt in FORMATS:
                check(u["fingerprint"](manager.dest(fmt)) == first["hashes"][fmt], "restore mismatch")
    print("0.1.0 ->", version, "-> 0.1.0 verified, all formats. Offline feed, temp home.")
    return name


def main(mount, source, previous, output):
    check(sys.platform == "darwin", "requires macOS")
    u = runpy.run_path(str(PROJECT / "updater/update.py"))
    archive, hashes = package(mount, source, u)
    with tempfile.TemporaryDirectory() as tmp:
        name = cycle(previous.read_bytes(), archive, hashes, u["VERSION"], Path(tmp))
    output.mkdir(exist_ok=False)
    (output / name).write_bytes(archive)
    (output / (name + ".sha256")).write_text(f"{digest(archive)}  {name}\n", encoding="ascii")


if __name__ == "__main__":
    main(Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), Path(sys.argv[4]))

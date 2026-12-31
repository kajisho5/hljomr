"""Optional, per-user Nocturne Response installer and login updater (Python >=3.10)."""
import argparse
from contextlib import contextmanager
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
import uuid
import zipfile

VERSION = "0.2.0"
NAME = "Nocturne Response"
LABEL = "com.seventh-well.nocturne-response.update"
REPO = "kajisho5/hljomr"
API = f"https://api.github.com/repos/{REPO}/releases?per_page=100"
TAG = "nocturne-response-v"
VERSION_RE = r"(?:0|[1-9][0-9]{0,7})(?:\.(?:0|[1-9][0-9]{0,7})){2}"
ZIP_LIMIT = 96 << 20
TOTAL_LIMIT = 256 << 20


def require(ok, message):
    if not ok:
        raise ValueError(message)


def layout(system, machine, home, local):
    machine = machine.lower()
    x64 = machine in {"amd64", "x86_64"}
    if system == "Darwin" and (x64 or machine == "arm64"):
        base = home / "Library/Audio/Plug-Ins"
        dirs = {"vst3": base / "VST3", "clap": base / "CLAP", "au": base / "Components"}
        return "macos-universal", home / "Library/Application Support" / NAME, dirs
    if system == "Windows" and x64:
        require(local and Path(local).is_absolute(), "LOCALAPPDATA unavailable")
        base = Path(local) / "Programs/Common"
        return "windows-x64", Path(local) / NAME, {"vst3": base / "VST3", "clap": base / "CLAP"}
    if system == "Linux" and x64:
        return "linux-x64", home / ".local/share" / NAME, {"vst3": home / ".vst3", "clap": home / ".clap"}
    raise ValueError("unsupported system or architecture")


def filename(fmt):
    return NAME + {"vst3": ".vst3", "clap": ".clap", "au": ".component"}[fmt]


def binary(target, fmt, bundle):
    if target == "macos-universal":
        return bundle / "Contents/MacOS" / NAME
    if fmt == "clap":
        return bundle
    if target == "linux-x64":
        return bundle / "Contents/x86_64-linux" / (NAME + ".so")
    return bundle / "Contents/x86_64-win" / (NAME + ".vst3")


class GitHubRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        url = urllib.parse.urlsplit(newurl)
        require(url.scheme == "https" and url.netloc in {
            "release-assets.githubusercontent.com", "objects.githubusercontent.com"
        } and req.host == "github.com", "unexpected redirect")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch(url, limit):
    request = urllib.request.Request(url, headers={"User-Agent": "Nocturne-Response/" + VERSION})
    with urllib.request.build_opener(GitHubRedirect()).open(request, timeout=25) as stream:
        data = stream.read(limit + 1)
        require(stream.status == 200 and len(data) <= limit, "invalid GitHub response")
        return data


def version_key(version):
    require(re.fullmatch(VERSION_RE, version), "invalid version")
    return tuple(map(int, version.split(".")))


def download(target, current):
    releases = json.loads(fetch(API, 8 << 20))
    require(isinstance(releases, list), "bad release index")
    candidates = {
        r["tag_name"][len(TAG):]: r for r in releases
        if r["draft"] is False and r["prerelease"] is False
        and re.fullmatch(TAG + VERSION_RE, r["tag_name"])
    }
    latest = max(candidates, key=version_key, default=current)
    if version_key(latest) <= version_key(current):
        return None
    name = f"Nocturne-Response-v{latest}-{target}.zip"
    url = f"https://github.com/{REPO}/releases/download/{TAG}{latest}/{name}"
    assets = [a for a in candidates[latest]["assets"] if a["name"] == name]
    require(len(assets) == 1, "release asset missing or duplicated")
    asset = assets[0]
    require(asset["state"] == "uploaded" and asset["browser_download_url"] == url,
            "unexpected release asset")
    size, digest = asset["size"], asset.get("digest")
    require(type(size) is int and 0 < size <= ZIP_LIMIT, "invalid asset size")
    require(isinstance(digest, str) and re.fullmatch(r"sha256:[a-f0-9]{64}", digest),
            "missing GitHub SHA-256")
    data = fetch(url, size)
    require(len(data) == size and "sha256:" + hashlib.sha256(data).hexdigest() == digest,
            "release SHA-256 mismatch")
    return latest, data


def unpack(data, stage, formats):
    roots = {filename(fmt) for fmt in formats}
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        entries = archive.infolist()
        require(len(entries) <= 2048 and sum(e.file_size for e in entries) <= TOTAL_LIMIT,
                "archive exceeds limits")
        seen = set()
        for entry in entries:
            name = entry.filename.removesuffix("/")
            parts = name.split("/")
            # Only portable file names. Refuse aliases and links even in ignored parts.
            require(entry.orig_filename == entry.filename and name.casefold() not in seen
                    and all(re.fullmatch(r"[A-Za-z0-9_ .()+-]{1,128}", p)
                            and not p.endswith((".", " "))
                            and not re.fullmatch(r"(?:con|nul|aux|prn|com\d|lpt\d)(?:\..*)?",
                                                 p, re.I) for p in parts),
                    "unsafe or duplicate ZIP path")
            seen.add(name.casefold())
            kind = stat.S_IFMT(entry.external_attr >> 16)
            require(kind in (0, stat.S_IFDIR if entry.is_dir() else stat.S_IFREG)
                    and not entry.flag_bits & 1, "unsupported ZIP member")
            if parts[0] not in roots or entry.is_dir():
                continue
            dest = stage.joinpath(*parts)
            dest.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(entry) as src, dest.open("xb") as dst:
                shutil.copyfileobj(src, dst)


def regular(path):
    meta = path.lstat()
    require(not (getattr(meta, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT)
            and (stat.S_ISDIR(meta.st_mode) or stat.S_ISREG(meta.st_mode)),
            f"unsupported path or link: {path}")


def fingerprint(path):
    # ZIPs contain files only. Ignore empty directories, but reject links anywhere.
    files = []

    def walk(p):
        regular(p)
        if p.is_dir():
            for child in sorted(p.iterdir(), key=lambda c: c.name):
                walk(child)
        else:
            digest = hashlib.sha256()
            with p.open("rb") as src:
                for chunk in iter(lambda: src.read(1 << 20), b""):
                    digest.update(chunk)
            files.append((p.relative_to(path).as_posix(), digest.hexdigest()))

    walk(path)
    return hashlib.sha256(json.dumps(files).encode()).hexdigest()


def atomic(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        tmp.write(data)
        tmp.flush()
        os.fsync(tmp.fileno())
    os.replace(tmp.name, path)


@contextmanager
def exclusive(root):
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    regular(root)
    with (root / "lock").open("a+b") as handle:
        if sys.platform == "win32":
            import msvcrt
            handle.seek(0)
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def login(root, enable):
    script = root / "update.py"
    python = Path(sys.executable)
    if sys.platform == "win32":
        import winreg
        key = r"Software\Microsoft\Windows\CurrentVersion\Run"
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, key) as user:
            if enable:
                exe = python.with_name("pythonw.exe")
                cmd = f'"{exe}" -I "{script}" scheduled'
                require(exe.is_file() and len(cmd) < 260, "pythonw.exe missing or command too long")
                winreg.SetValueEx(user, LABEL, 0, winreg.REG_SZ, cmd)
            else:
                try:
                    winreg.DeleteValue(user, LABEL)
                except FileNotFoundError:
                    pass
        return
    if sys.platform == "darwin":
        path = Path.home() / "Library/LaunchAgents" / (LABEL + ".plist")
        data = plistlib.dumps({"Label": LABEL, "RunAtLoad": True,
                               "ProgramArguments": [str(python), "-I", str(script), "scheduled"]})
    else:
        config = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
        require(config.is_absolute(), "invalid XDG_CONFIG_HOME")
        path = config / "autostart" / (LABEL + ".desktop")

        def quote(arg):
            require(all(c.isprintable() and c not in '"$`\\' for c in str(arg)),
                    "unsupported characters in desktop startup path")
            return '"' + str(arg).replace("%", "%%") + '"'

        command = f"{quote(python.as_posix())} -I {quote(script.as_posix())} scheduled"
        data = f"[Desktop Entry]\nType=Application\nName={NAME} Update\nExec={command}\nTerminal=false\n".encode()
    if enable:
        path.parent.mkdir(parents=True, exist_ok=True)
        atomic(path, data)
    else:
        path.unlink(missing_ok=True)


class Manager:
    def __init__(self, target, root, dirs):
        self.target, self.root, self.dirs = target, root, dirs
        self.state = root / "state.json"
        self.journal = root / "pending.json"

    def dest(self, fmt):
        return self.dirs[fmt] / filename(fmt)

    def backup(self, transaction):
        require(re.fullmatch("[a-f0-9]{32}", transaction), "invalid backup ID")
        return self.root / ("backup-" + transaction)

    def load(self):
        if not self.state.exists():
            return {}
        state = json.loads(self.state.read_bytes())
        require(state["target"] == self.target, "platform changed")
        return state

    def save(self, state):
        atomic(self.state, json.dumps(state, indent=2).encode())

    def recover(self):
        if not self.journal.exists():
            return
        pending = json.loads(self.journal.read_bytes())
        token = pending["id"]
        if self.load().get("id") != token:
            backup = self.backup(token)
            for fmt, digest in pending["hashes"].items():
                dest = self.dest(fmt)
                old = backup / filename(fmt)
                if not old.exists() and fmt not in pending["absent"]:
                    continue
                if os.path.lexists(dest):
                    require(fingerprint(dest) == digest, f"manual recovery needed: {dest}")
                    dest.rename(backup / (fmt + ".interrupted"))
                if old.exists():
                    old.rename(dest)
            shutil.rmtree(backup, ignore_errors=True)
        self.journal.unlink()

    def replace(self, state, formats, version, stage, rollback=False):
        hashes, absent = {}, []
        for fmt in formats:
            dest = self.dest(fmt)
            dest.parent.mkdir(parents=True, exist_ok=True)
            regular(dest.parent)
            require(dest.parent.stat().st_dev == self.root.stat().st_dev, "different volumes")
            bundle = stage / filename(fmt)
            exe = binary(self.target, fmt, bundle)
            hashes[fmt] = fingerprint(bundle)
            require(exe.is_file() and exe.stat().st_size, f"missing binary: {exe}")
            if self.target != "windows-x64":
                exe.chmod(0o755)
            if self.target == "macos-universal":
                subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(bundle)],
                               check=True, timeout=15)
            if state:
                require(fingerprint(dest) == state["hashes"][fmt], f"modified plug-in: {dest}")
            elif os.path.lexists(dest):
                require(fingerprint(dest) == hashes[fmt], f"different plug-in exists: {dest}")
            else:
                absent.append(fmt)
        if rollback:
            require(hashes == state["previous"]["hashes"], "backup changed")
        token = uuid.uuid4().hex
        backup = self.backup(token)
        backup.mkdir()
        result = {"target": self.target, "version": version, "id": token, "hashes": hashes,
                  "enabled": bool(state and state["enabled"] and not rollback)}
        if state and not rollback:
            result["previous"] = {"version": state["version"], "hashes": state["hashes"]}
        atomic(self.journal, json.dumps({"id": token, "hashes": hashes, "absent": absent}).encode())
        try:
            for fmt in formats:
                dest = self.dest(fmt)
                if state:
                    dest.rename(backup / filename(fmt))
                elif fmt not in absent:
                    continue  # Existing byte-identical local installation.
                (stage / filename(fmt)).rename(dest)
            self.save(result)
        finally:
            self.recover()
        if "previous" in state:
            shutil.rmtree(self.backup(state["id"]), ignore_errors=True)
        if not result.get("previous"):
            shutil.rmtree(backup, ignore_errors=True)
        return result

    def copy_stage(self, source, formats, stage):
        for fmt in formats:
            src, dst = source / filename(fmt), stage / filename(fmt)
            fingerprint(src)  # Reject links before copying.
            if src.is_dir():
                shutil.copytree(src, dst)
            else:
                shutil.copy2(src, dst)

    def execute(self, action, formats=()):
        self.recover()
        state = self.load()
        if action == "status" or (action == "scheduled" and not state.get("enabled")):
            return state
        if action == "enable":
            selected = list(dict.fromkeys(formats or state.get("hashes") or ["vst3"]))
            require(set(selected) <= self.dirs.keys(), "unsupported format")
            if state:
                require(set(selected) == state["hashes"].keys(), "installed formats differ")
            else:
                with tempfile.TemporaryDirectory(dir=self.root) as tmp:
                    self.copy_stage(Path(__file__).resolve().parent.parent, selected, Path(tmp))
                    state = self.replace({}, selected, VERSION, Path(tmp))
            atomic(self.root / "update.py", Path(__file__).read_bytes())
            login(self.root, True)
            state["enabled"] = True
            self.save(state)
        elif action == "disable":
            if state:
                state["enabled"] = False
                self.save(state)
            login(self.root, False)
        else:
            require(state, "run enable from an extracted official package first")
            formats = list(state["hashes"])
            with tempfile.TemporaryDirectory(dir=self.root) as tmp:
                stage = Path(tmp)
                if action == "rollback":
                    require("previous" in state, "no previous version")
                    self.copy_stage(self.backup(state["id"]), formats, stage)
                    state = self.replace(state, formats, state["previous"]["version"], stage, True)
                    login(self.root, False)
                else:
                    update = download(self.target, state["version"])
                    if update:
                        version, data = update
                        unpack(data, stage, formats)
                        state = self.replace(state, formats, version, stage)
        return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["enable", "check", "disable", "rollback", "status", "scheduled"])
    parser.add_argument("formats", nargs="*", metavar="FORMAT", help="enable only: vst3, clap, au (Mac)")
    args = parser.parse_args()
    if args.formats and args.action != "enable":
        parser.error("formats apply to enable only")
    manager = Manager(*layout(platform.system(), platform.machine(), Path.home(),
                              os.environ.get("LOCALAPPDATA")))
    with exclusive(manager.root):
        try:
            result = manager.execute(args.action, args.formats)
        except Exception as exc:
            if args.action == "scheduled":
                # Do not record temporary GitHub download URLs or credentials.
                atomic(manager.root / "last-check.txt", (type(exc).__name__ + "\n").encode())
                return 1
            raise
        if args.action == "scheduled":
            atomic(manager.root / "last-check.txt", (result.get("version", "disabled") + "\n").encode())
        else:
            print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:
        sys.exit(f"{NAME}: {exc}")

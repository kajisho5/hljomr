"""Offline tests only. Every write is made inside an isolated fixture."""
from contextlib import ExitStack
import hashlib
import io
import json
from pathlib import Path
import plistlib
import stat
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch
import zipfile

import update as u


def zipped(items):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as out:
        for name, data in items:
            out.writestr(name, data)
    return buf.getvalue()


def release(data, target="windows-x64", version="0.2.10"):
    name = f"Nocturne-Response-v{version}-{target}.zip"
    tag = u.TAG + version
    return {"tag_name": tag, "draft": False, "prerelease": False, "assets": [
        {"name": name, "state": "uploaded", "size": len(data),
         "browser_download_url": f"https://github.com/kajisho5/hljomr/releases/download/{tag}/{name}",
         "digest": "sha256:" + hashlib.sha256(data).hexdigest()}
    ]}


class Releases(unittest.TestCase):
    def test_semantic_order_and_stable_only(self):
        data = b"payload"
        meta = [release(data, version="0.2.9"), release(data),
                dict(release(data, version="4.0.0"), prerelease=True),
                dict(release(data, version="5.0.0"), draft=True),
                {"tag_name": "another-v9.0.0", "draft": False, "prerelease": False}]
        with patch.object(u, "fetch", side_effect=[json.dumps(meta), data, json.dumps(meta)]):
            self.assertEqual(u.download("windows-x64", "0.1.0"), ("0.2.10", data))
            self.assertIsNone(u.download("windows-x64", "0.2.10"))

    def test_fail_closed(self):
        for change in [{"digest": None}, {"digest": "sha256:" + "0"*64},
                       {"size": 2}, {"size": u.ZIP_LIMIT + 1}, {"name": "x.zip"},
                       {"state": "new"}, {"browser_download_url": "https://example.org/bad"}]:
            with self.subTest(change=change):
                meta = release(b"x")
                meta["assets"][0].update(change)
                with patch.object(u, "fetch", side_effect=[json.dumps([meta]), b"x"]):
                    with self.assertRaises(ValueError):
                        u.download("windows-x64", "0.1.0")

    def test_redirect(self):
        handler = u.GitHubRedirect()
        req = u.urllib.request.Request("https://github.com/owner/repo")
        for host in ["http://release-assets.githubusercontent.com", "https://arbitrary.net",
                     "https://github.com@outside.example"]:
            with self.assertRaises(ValueError):
                handler.redirect_request(req, None, 302, "", {}, host)


class Installation(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(dir=Path(__file__).parent)
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name).absolute()
        self.script = self.base / "dist/updater/update.py"
        self.script.parent.mkdir(parents=True)
        self.script.write_bytes(b"# test only")
        self.home = self.base / "home"
        self.manager = u.Manager(*u.layout("Windows", "AMD64", self.home, self.home / "Data"))
        self.manager.root.mkdir(parents=True)
        stack = ExitStack()
        self.addCleanup(stack.close)
        stack.enter_context(patch.object(u, "__file__", str(self.script)))
        self.login = stack.enter_context(patch.object(u, "login"))
        self.fetch = stack.enter_context(patch.object(u, "fetch", side_effect=AssertionError))
        self.package(self.manager)

    def package(self, manager):
        files = []
        for fmt in manager.dirs:
            member = u.binary(manager.target, fmt, Path(u.filename(fmt)))
            local = self.script.parent.parent / member
            local.parent.mkdir(parents=True, exist_ok=True)
            local.write_bytes(b"original")
            files.append((member.as_posix(), b"new"))
        self.data = zipped(files + [("updater/update.py", b"ignored")])
        self.fetch.side_effect = [json.dumps([release(self.data, manager.target)]), self.data]

    def check_original(self):
        for fmt in self.manager.dirs:
            self.assertEqual(u.binary(self.manager.target, fmt, self.manager.dest(fmt)).read_bytes(),
                             b"original")

    def test_full_cycle(self):
        m = self.manager
        self.assertTrue(m.execute("enable", ["clap", "vst3"])["enabled"])
        self.login.assert_called_once_with(m.root, True)
        self.assertEqual(m.execute("scheduled")["version"], "0.2.10")
        self.assertEqual(m.dest("clap").read_bytes(), b"new")
        self.assertEqual((m.root / "update.py").read_bytes(), self.script.read_bytes())
        self.assertEqual(m.execute("rollback")["version"], u.VERSION)
        self.check_original()
        self.login.assert_called_with(m.root, False)
        self.assertFalse(m.execute("scheduled")["enabled"])
        self.assertEqual(self.fetch.call_count, 2)
        self.assertTrue(m.execute("enable")["enabled"])
        self.assertFalse(m.execute("disable")["enabled"])

    def test_nonwindows(self):
        for system, arch in (("Linux", "x86_64"), ("Darwin", "arm64")):
            with self.subTest(system=system), patch.object(u.subprocess, "run") as verify:
                self.script = self.base / system / "dist/updater/update.py"
                self.script.parent.mkdir(parents=True)
                self.script.write_bytes(b"# test only")
                u.__file__ = str(self.script)
                m = u.Manager(*u.layout(system, arch, self.home, None))
                m.root.mkdir(parents=True)
                self.package(m)
                m.execute("enable", list(m.dirs))
                self.assertEqual(m.execute("check")["version"], "0.2.10")
                self.assertEqual(verify.call_count, 6 if system == "Darwin" else 0)
                for fmt in m.dirs:
                    exe = u.binary(m.target, fmt, m.dest(fmt))
                    self.assertEqual(exe.read_bytes(), b"new")
                    if sys.platform != "win32":
                        self.assertTrue(exe.stat().st_mode & stat.S_IXUSR)

    def test_existing_and_modified(self):
        m = self.manager
        m.dest("clap").parent.mkdir(parents=True)
        m.dest("clap").write_bytes(b"private")
        with self.assertRaises(ValueError):
            m.execute("enable", ["vst3", "clap"])
        self.login.assert_not_called()
        self.assertFalse(m.dest("vst3").exists())
        m.dest("clap").write_bytes(b"original")
        m.execute("enable", ["vst3", "clap"])
        m.dest("clap").write_bytes(b"edited")
        with self.assertRaises(ValueError):
            m.execute("check")
        self.assertEqual(m.dest("clap").read_bytes(), b"edited")

    def test_partial_failure(self):
        m = self.manager
        m.execute("enable", ["vst3", "clap"])
        rename = Path.rename

        def busy(src, dst):
            if src == m.dest("clap"):
                raise PermissionError("in use")
            return rename(src, dst)

        with patch.object(Path, "rename", busy), self.assertRaises(PermissionError):
            m.execute("check")
        self.assertEqual(m.load()["version"], u.VERSION)
        self.check_original()
        self.assertFalse(m.journal.exists())

    def test_interrupted_swap(self):
        m = self.manager
        m.execute("enable", ["clap", "vst3"])
        with patch.object(m, "save", side_effect=OSError), patch.object(m, "recover"):
            with self.assertRaises(OSError):
                m.execute("check")
        self.assertTrue(m.journal.exists())
        m.execute("status")
        self.assertFalse(m.journal.exists())
        self.check_original()

    def test_archives(self):
        link = zipfile.ZipInfo("link")
        link.external_attr = stat.S_IFLNK << 16
        # ZipFile normalizes backslashes on Windows while writing. Inject the raw name.
        raw = zipped([("bad/x", b"x")]).replace(b"bad/x", b"bad\\x")
        with self.assertRaises(ValueError):
            u.unpack(raw, self.base / "stage", ["vst3"])
        for path in ["../escape", "a/../x", "a//b", "/abs", "C:/bad", "a:", "lpt1",
                     "aux.dll", "Same", "trailing.", link]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                u.unpack(zipped([("same", b"x"), (path, b"x")]), self.base / "stage", ["vst3"])
        self.assertFalse((self.base / "escape").exists())

    def test_lock(self):
        with u.exclusive(self.manager.root):
            with self.assertRaises(OSError):
                with u.exclusive(self.manager.root):
                    self.fail("concurrent update")


class Registration(unittest.TestCase):
    def test_login_commands(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent) as tmp:
            home = Path(tmp).absolute()
            root = home / "app data"
            config = home / "config"
            exe = home / "python.exe"
            exe.with_name("pythonw.exe").touch()
            registry = MagicMock()
            with patch.object(Path, "home", return_value=home), \
                    patch.dict(u.os.environ, {"XDG_CONFIG_HOME": str(config)}), \
                    patch.dict(sys.modules, {"winreg": registry}), \
                    patch.object(sys, "executable", str(exe)):
                with patch.object(sys, "platform", "win32"):
                    u.login(Path("app data"), True)
                    self.assertIn(' -I "', registry.SetValueEx.call_args.args[-1])
                    u.login(root, False)
                    registry.DeleteValue.assert_called_once()
                with patch.object(sys, "platform", "darwin"):
                    u.login(root, True)
                    path = home / "Library/LaunchAgents" / (u.LABEL + ".plist")
                    self.assertEqual(plistlib.loads(path.read_bytes())["ProgramArguments"][-1], "scheduled")
                    u.login(root, False)
                    self.assertFalse(path.exists())
                with patch.object(sys, "platform", "linux"):
                    u.login(root, True)
                    path = config / "autostart" / (u.LABEL + ".desktop")
                    self.assertIn(f'-I "{(root / "update.py").as_posix()}" scheduled',
                                  path.read_text(encoding="utf8"))
                    u.login(root, False)
                    self.assertFalse(path.exists())

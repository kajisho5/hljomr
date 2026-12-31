"""Exercise the publication boundary in a throwaway Git repository."""
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class Publication(unittest.TestCase):
    def test_seal_and_revision(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "tools").mkdir()
            script = root / "tools/disclosure.py"
            shutil.copyfile(Path(__file__).with_name("disclosure.py"), script)

            def git(*args):
                subprocess.run(["git", *args], cwd=root, check=True, capture_output=True)

            def run(*args, ok=True):
                p = subprocess.run([sys.executable, str(script), *args], cwd=root,
                                   capture_output=True, text=True)
                self.assertEqual(p.returncode == 0, ok, p.stderr)

            git("init", "-q")
            git("config", "user.name", "Test")
            git("config", "user.email", "test@example.invalid")
            git("commit", "--allow-empty", "-m", "base")
            source = root / "instruments/test/voice.rs"
            source.parent.mkdir(parents=True)
            source.write_text("first")
            git("add", ".")
            run("check", ok=False)
            run("seal", "I-001", ok=False)
            report = root / "docs/disclosure/I-001/README.md"
            report.parent.mkdir(parents=True)
            report.write_text("test report")
            git("add", ".")
            run("seal", "I-001")
            run("seal", "I-001", ok=False)
            git("add", ".")
            run("check")
            git("commit", "-m", "one")
            report.write_text("altered")
            git("add", ".")
            run("check", ok=False)
            git("restore", "--staged", "--worktree", "docs")
            report = root / "docs/disclosure/I-002/README.md"
            report.parent.mkdir()
            report.write_text("second report")
            source.write_text("next")
            git("add", ".")
            run("seal", "I-002")
            git("add", ".")
            run("check")
            source.write_text("late change")
            git("add", ".")
            run("check", ok=False)


if __name__ == "__main__":
    unittest.main()

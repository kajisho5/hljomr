"""Exercise the publication boundary in a throwaway Git repository."""
import json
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
                return p.stdout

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
            # A newly added research input without a report used to pass.
            config = source.with_suffix(".json")
            config.write_text("{}")
            git("add", ".")
            run("check", ok=False)
            git("rm", "-q", "-f", str(config))
            citation = root / "CITATION.cff"
            citation.write_text("test")
            git("add", ".")
            run("check", ok=False)
            git("rm", "-q", "-f", str(citation))
            initial = run("audit")
            self.assertEqual(json.loads(initial)["records"][0]["id"], "I-001")
            report.write_text("altered")
            git("add", ".")
            run("check", ok=False)
            git("restore", "--staged", "--worktree", "docs")
            report = root / "docs/disclosure/I-002/README.md"
            report.parent.mkdir()
            report.write_text("   ")
            git("add", ".")
            run("seal", "I-002", ok=False)
            report.write_text("second report")
            source.write_text("next")
            git("add", ".")
            run("seal", "I-002")
            git("add", ".")
            run("check")
            git("commit", "-m", "two")
            history = run("audit")
            self.assertEqual(len(json.loads(history)["records"]), 2)
            self.assertEqual(run("audit", "--ref", "HEAD~1"), initial)
            source.write_text("late change")
            git("add", ".")
            run("check", ok=False)
            self.assertEqual(run("audit"), history)
            # Simulate bypassing CI, including edit followed by a revert.
            report.write_text("overwritten")
            git("add", ".")
            git("commit", "-m", "rewrite")
            git("revert", "--no-edit", "HEAD")
            run("audit", ok=False)
            git("switch", "-q", "--detach", "HEAD~3")
            # A dishonest manifest introduced in the same commit must fail too.
            manifest = root / "docs/disclosure/I-003.sha256"
            new_report = root / "docs/disclosure/I-003/README.md"
            new_report.parent.mkdir()
            new_report.write_text("third report")
            run("seal", "I-003", ok=False)
            git("add", ".")
            run("seal", "I-003")
            manifest.write_text("0" * 64 + manifest.read_text()[64:])
            git("add", ".")
            git("commit", "-m", "incorrect hash")
            run("audit", ok=False)


if __name__ == "__main__":
    unittest.main()

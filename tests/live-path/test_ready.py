"""The lock of the trial recipe, on a synthetic repository and bundle."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "crates/platform-macos/LivePath"))
import ready  # noqa: E402

PAGE = "https://page.fixture.test/"
BYTES = {"apple": b"{}", "rootca3": b"root", "e2m01": b"leaf"}


def git(root, *command):
    identity = ["-c", "user.name=fixture", "-c", "user.email=fixture@fixture.test", "-c", "core.hooksPath=/dev/null"]
    return subprocess.run(["git", *identity, *command], cwd=root, check=True, capture_output=True, text=True).stdout


class Ready(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        base = Path(work.name).resolve()
        self.root, self.folder = base / "repository", base / "bundle"
        material = self.root / ready.MATERIAL
        material.parent.mkdir(parents=True)
        for place, _ in ready.CERTIFICATES.values():
            target = Path(os.path.normpath(material.parent / place))
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / target.relative_to(self.root), target)
        snapshot = {"ct": dict(sha256=ready.digest(BYTES["apple"]), fetched=9, version=525, asset_version=33)}
        snapshot["authority"] = "e2m01"
        for name in ("rootca3", "e2m01"):
            snapshot[name] = dict(sha256=ready.digest(BYTES[name]), number=300, fetched=8)
        self.block = ready.render(PAGE, [snapshot])
        material.write_text("// before\n" + self.block)
        git(self.root, "init", "-q")
        self.commit()
        self.folder.mkdir(mode=0o700)
        for name, file in ((name, ready.FILES[name]) for name in BYTES):
            (self.folder / file).write_bytes(BYTES[name])
            (self.folder / file).chmod(0o600)

    def commit(self):
        git(self.root, "add", "-A")
        git(self.root, "commit", "-qm", "fixture")
        self.head = git(self.root, "rev-parse", "HEAD").strip()

    def check(self, page=PAGE, commit=None):
        ready.check(page, commit or self.head, str(self.folder), self.root)

    def refused(self, reason, **case):
        with self.assertRaisesRegex(ready.Refused, reason):
            self.check(**case)

    def test_the_repository_itself_is_locked(self):
        source = (ROOT / ready.MATERIAL).read_text()
        with self.assertRaisesRegex(ready.Refused, "empty"):
            ready.filled(source, "https://valid.rootca3.demo.amazontrust.com/")
        for script in ("activate.sh", "open.sh", "ready.py"):
            program = ["python3", "-IB"] if script.endswith("py") else ["sh"]
            path = ROOT / "crates/platform-macos/LivePath" / script
            for names in ({}, dict(TRIAL_PAGE=PAGE, TRIAL_COMMIT="0" * 40, TRIAL_EVIDENCE_DIR="/nowhere")):
                ended = subprocess.run([*program, path], cwd=ROOT, env={"PATH": os.environ["PATH"], **names},
                                       stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=20)
                self.assertEqual(ended.returncode, 1)
                self.assertIn("Trial build refused.", ended.stderr)
                self.assertEqual(ended.stdout, "")

    def test_a_complete_bundle_passes_for_its_own_page_and_commit_only(self):
        self.check()
        self.refused("another page", page="https://other.fixture.test/")
        self.refused("another page", page=PAGE + "more")
        self.refused("one exact page", page=PAGE + "?a")
        self.refused("another commit", commit="0" * 40)
        (self.root / "extra").touch()
        self.refused("changes")

    def test_an_edited_constant_is_refused(self):
        material = self.root / ready.MATERIAL
        for edited in (self.block.replace("version: 525", "version: 0525"), self.block + "// after\n",
                       self.block.replace("TRIAL_EVIDENCE_DIR", "OTHER_DIR"), self.block * 2,
                       self.block.replace('path: "/"', 'path: "/a"'), ready.EMPTY + "\n",
                       self.block.replace("0x01, 0x2c,", "0x2c,")):
            material.write_text(edited)
            self.commit()
            with self.subTest(edited=edited[-60:]):
                self.refused("bundle")

    def test_changed_shared_or_spent_evidence_is_refused(self):
        file = self.folder / "apple.json"
        file.write_bytes(b"{} ")
        self.refused("differs")
        file.write_bytes(BYTES["apple"])
        file.chmod(0o644)
        self.refused("others can reach")
        file.chmod(0o600)
        self.check()
        # open.sh leaves this file, so the one load cannot be repeated.
        (self.folder / "opened").touch()
        self.refused("opened trial")
        (self.folder / "opened").unlink()
        self.folder.chmod(0o755)
        self.refused("not private")
        inside = self.root / "bundle"
        self.folder.chmod(0o700)
        shutil.move(self.folder, inside)
        self.folder = inside
        with self.assertRaises(ready.Refused):
            self.check()


if __name__ == "__main__":
    unittest.main()

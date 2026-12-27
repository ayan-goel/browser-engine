"""The lock of the trial recipe, on a synthetic repository and bundle."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "crates/platform-macos/LivePath"))
import ready  # noqa: E402

from synthetic import inputs, policy  # noqa: E402

PAGE = "https://page.fixture.test/"
BYTES = {"apple": inputs()["apple"], "rootca3": b"root", "e2m01": b"leaf"}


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
        self.snapshot = snapshot
        self.block = ready.render(PAGE, [snapshot])
        self.second = 100
        self.expiry = {"rootca3": 200000, "e2m01": 100000}
        # Use a synthetic review, issuer result and clock. The lock still
        # enforces every digest, lifetime and floor on the resulting inputs.
        for name, replacement in [
            ("now", lambda: self.second),
            ("check_crl", self.verify),
            ("APPROVED", (policy(inputs()),)),
        ]:
            substitute = patch.object(ready, name, replacement)
            substitute.start()
            self.addCleanup(substitute.stop)
        material.write_text("// before\n" + self.block)
        git(self.root, "init", "-q")
        self.commit()
        self.folder.mkdir(mode=0o700)
        for name, file in ((name, ready.FILES[name]) for name in BYTES):
            (self.folder / file).write_bytes(BYTES[name])
            (self.folder / file).chmod(0o600)

    def verify(self, role, raw, now):
        return dict(issued=2, expires=self.expiry[role], number=300, sha256=ready.digest(raw))

    def commit(self):
        git(self.root, "add", "-A")
        git(self.root, "commit", "-qm", "fixture")
        self.head = git(self.root, "rev-parse", "HEAD").strip()

    def check(self, page=PAGE, commit=None):
        return ready.check(page, commit or self.head, str(self.folder), self.root)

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

    def test_fetch_limits_and_signed_expiry_are_exclusive(self):
        self.second = 8 + 86400 - 1
        self.assertEqual(self.check(), 1)
        self.second += 1
        self.refused("lifetime")
        self.second = 100
        for role, previous in self.expiry.copy().items():
            self.expiry[role] = 101
            self.assertEqual(self.check(), 1)
            self.expiry[role] = 100
            self.refused("lifetime")
            self.expiry[role] = previous
        self.second = 8
        self.refused("future")

    def test_time_spent_checking_and_waiting_can_consume_the_window(self):
        self.expiry["rootca3"] = 1000
        with patch.object(ready, "now", side_effect=[100, 99]):
            self.refused("regressed")
        with patch.object(ready, "now", side_effect=[100, 1000]):
            self.refused("lifetime")
        ready.opening_window(self.check())
        self.second += 1
        with self.assertRaisesRegex(ready.Refused, "15 minutes"):
            ready.opening_window(self.check())

    def test_stale_ct_and_lower_issuer_numbers_are_refused(self):
        self.second = 9 + 7 * 86400
        self.refused("CT list")
        self.second = 100
        with patch.object(ready, "check_crl", side_effect=lambda *a: {**self.verify(*a), "number": 299}):
            self.refused("rollback")
        with patch.object(ready, "check_crl", side_effect=ValueError("private")):
            self.refused("CRL verification failed")

    def test_prior_review_and_floors_must_still_cover_the_checked_bytes(self):
        with patch.object(ready, "APPROVED", (policy(inputs(version=526)),)):
            self.refused("unreviewed CT list")
        with patch.object(ready, "APPROVED", ()):
            self.refused("unreviewed")
        with patch.object(ready, "check_crl", side_effect=lambda *a: {**self.verify(*a), "sha256": "f"*64}):
            self.refused("different CRL bytes")
        self.snapshot["ct"]["asset_version"] += 1
        (self.root / ready.MATERIAL).write_text(ready.render(PAGE, [self.snapshot]))
        self.commit()
        self.refused("rollback")

    def test_window_tracks_the_earliest_fetch_independently(self):
        for role in ("rootca3", "e2m01"):
            self.snapshot[role]["fetched"] = 6
            (self.root / ready.MATERIAL).write_text(ready.render(PAGE, [self.snapshot]))
            self.commit()
            self.second = 6 + 86400 - 1
            self.assertEqual(self.check(), 1)
            self.second += 1
            self.refused("lifetime")
            self.snapshot[role]["fetched"] = 8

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

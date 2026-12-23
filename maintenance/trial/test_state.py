"""Exercise the local refresh boundary with no network dependency."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from state import Store, Refused


class Lifecycle(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.folder = Path(work.name) / "local"

    def test_restart_after_failure_and_rollback(self):
        with Store(self.folder) as store:
            store.reserve(200000)
            with self.assertRaises(Refused):
                with Store(self.folder):
                    self.fail("parallel access")
        for ts in (199999, 200000, 286399):
            with Store(self.folder) as store, self.assertRaises(Refused):
                store.reserve(ts)
        with Store(self.folder) as store:
            store.reserve(286400)
            self.assertEqual(store.snapshots, [])

    def test_refuse_untrusted_paths_and_damaged_record(self):
        self.folder.mkdir(mode=0o700)
        os.chmod(self.folder, 0o755)
        with self.assertRaises(Refused):
            with Store(self.folder):
                self.fail("shared directory")
        os.chmod(self.folder, 0o700)
        record = self.folder / "record.json"
        record.symlink_to("absent")
        with self.assertRaises(Refused):
            with Store(self.folder):
                self.fail("linked record")
        record.unlink()
        record.write_text("{}")
        record.chmod(0o600)
        with self.assertRaises(Refused):
            with Store(self.folder):
                self.fail("malformed record")

    def test_missing_record_and_extra_artifact_refuse_a_restart(self):
        self.folder.mkdir(mode=0o700)
        for name in (None, "unexpected"):
            if name:
                (self.folder / name).touch()
            with self.assertRaises(Refused):
                with Store(self.folder):
                    self.fail("admitted missing state")

    def test_first_run_and_bounded_history(self):
        for idx in range(1, 4):
            with Store(self.folder) as store:
                store.reserve(idx * 86400)
                store.replace({"generation": idx}, lambda: None)
        with Store(self.folder) as store:
            self.assertEqual(store.snapshots, [{"generation": 3}, {"generation": 2}])
        self.assertEqual(self.folder.stat().st_mode & 0o777, 0o700)
        self.assertEqual([p.name for p in self.folder.iterdir()], ["record.json"])
        self.assertEqual((self.folder / "record.json").stat().st_mode & 0o777, 0o600)

"""Portable controls with five synthetic files and no real identities."""
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import inventory

TREE = "1" * 40
DIGEST = "e" * 64
GUEST = b"\0asm\x01\0\0\0renderer"
SYSTEM = "/usr/lib/libSystem.B.dylib"


def fake(*args):
    return {
        "lipo": "arm64",
        "otool": f"/private/tmp/unreported:\n\t{SYSTEM} (compatibility version 1.0.0)",
        "sw_vers": "27.2.1",
        "xcrun": "27.2",
        "rustc": "rustc 1.88.0",
        "swiftc": "Apple Swift version 6",
        "clang": "Apple clang version 20",
    }[args[0]]


class Inventory(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.app = self.root / "Browser.app"
        self.files = {}
        for role, path in inventory.artifacts.binaries(network=True).items():
            binary = self.app / "Contents" / path
            binary.parent.mkdir(parents=True, exist_ok=True)
            binary.write_bytes(role.encode() + (GUEST if role == "Raster" else b""))
            self.files[role] = binary
        for name, value in (("Cargo.lock", b"locked"), ("target/renderer.wasm", GUEST)):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(value)
        for obj, name, value in [(inventory.artifacts, "source", lambda: TREE),
                                  (inventory.artifacts, "output", fake)]:
            control = patch.object(obj, name, value)
            control.start()
            self.addCleanup(control.stop)

    def observe(self, tree=TREE):
        return inventory.artifacts.observe(self.app, tree, network=True, root=self.root)

    def test_role_map_is_independent_and_report_contains_no_local_path(self):
        before = self.observe()
        self.assertEqual(set(before["roles"]), {"Browser", "Launcher", "Raster", "Broker", "Network"})
        self.assertEqual(before["roles"]["Network"]["direct"], [SYSTEM])
        self.assertIn("Controlled", inventory.artifacts.binaries())
        self.assertNotIn("Network", inventory.artifacts.binaries())
        self.assertNotIn("/private/tmp", json.dumps(before))
        self.assertNotIn(str(self.root), json.dumps(before))
        self.assertNotIn("renderer", before["roles"]["Network"])

    def test_replaced_binary_and_changed_source_are_refused(self):
        before = self.observe()
        self.files["Network"].write_bytes(b"other")
        with self.assertRaises(ValueError):
            inventory.same(before, self.observe())
        with self.assertRaises(ValueError):
            self.observe("2" * 40)

    def test_no_missing_or_extra_embedded_module(self):
        for role in ("Browser", "Broker", "Network", "Raster", "Launcher"):
            file = self.files[role]
            saved = file.read_bytes()
            file.write_bytes(saved + GUEST)
            with self.subTest(role=role), self.assertRaises(ValueError):
                self.observe()
            file.write_bytes(saved)
        self.files["Raster"].write_bytes(b"plain")
        with self.assertRaises(ValueError):
            self.observe()

    def test_symlinked_program_is_refused(self):
        file = self.files["Network"]
        file.unlink()
        file.symlink_to(self.files["Browser"])
        with self.assertRaises(ValueError):
            self.observe()

    def test_trial_report_cannot_read_an_unready_build(self):
        script = Path(__file__).with_name("inventory.py")
        for args in [[], ["--trial"], ["--trial", DIGEST]]:
            result = subprocess.run([sys.executable, "-IB", script, *args],
                                    cwd=self.root, env={}, capture_output=True, timeout=5)
            self.assertEqual(result.returncode, 1 if len(args) == 2 else 2)
            self.assertEqual(result.stdout, b"")
            if len(args) == 2:
                self.assertEqual(result.stderr, b"Trial inventory refused.\n")

    def test_only_the_exact_approved_identity_matches(self):
        record = self.observe()
        record["code_directory_sha256"] = DIGEST
        inventory.require_identity(record, DIGEST)
        for changed in [DIGEST[:40], DIGEST.upper(), DIGEST[:-1]+"0", "f"*64]:
            with self.assertRaises(ValueError):
                inventory.require_identity(record, changed)


if __name__ == "__main__":
    unittest.main()

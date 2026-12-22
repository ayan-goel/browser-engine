"""All mutations stay in a synthetic cache. Never edit the shared registry."""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import tarfile
from tempfile import TemporaryDirectory
import unittest

from sources import SourceError, verify_source


class UnpackedSource(unittest.TestCase):
    def setUp(self):
        cache = TemporaryDirectory(prefix="audit-source-test-")
        self.addCleanup(cache.cleanup)
        root = Path(cache.name)
        self.source = root / "fixture-1"
        self.archive = root / "fixture-1.crate"
        self.files = {
            "Cargo.toml": b"manifest",
            "build.rs": b"build",
            "src/lib.rs": b"lib",
            "crypto/core.c": b"code",
            "pregenerated/core-ios64.S": b"asm",
            ".cargo_vcs_info.json": b'{"git":{"sha1":"fixture","dirty":true}}',
        }
        for name, data in self.files.items():
            path = self.source / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(data)
        (self.source / ".cargo-ok").write_bytes(b'{"v":1}')
        self.pack()

    def pack(self, extra=None):
        with tarfile.open(self.archive, "w:gz") as crate:
            for name, data in self.files.items():
                entry = tarfile.TarInfo(f"fixture-1/{name}")
                entry.size = len(data)
                crate.addfile(entry, BytesIO(data))
            if extra:
                crate.addfile(extra)
        self.digest = sha256(self.archive.read_bytes()).hexdigest()

    def verify(self, revision=("fixture", True)):
        return verify_source(self.source, self.archive, "fixture-1", self.digest, revision)

    def test_exact_files_without_cargo_marker(self):
        self.assertEqual(self.verify(), set(map(Path, self.files)))

    def test_change_same_length(self):
        for name, data in self.files.items():
            with self.subTest(name=name):
                path = self.source / name
                path.write_bytes(b"x" * len(data))
                with self.assertRaisesRegex(SourceError, "changed"):
                    self.verify()
                path.write_bytes(data)

    def test_missing_native_file(self):
        for name in ["crypto/core.c", "pregenerated/core-ios64.S"]:
            with self.subTest(name=name):
                path = self.source / name
                path.unlink()
                with self.assertRaisesRegex(SourceError, "missing"):
                    self.verify()
                path.write_bytes(self.files[name])

    def test_extra_hidden_file_or_directory(self):
        for name in [".git", "src/.cargo-ok", "private-name"]:
            path = self.source / name
            if name == ".git":
                path.mkdir()
            else:
                path.touch()
            with self.assertRaisesRegex(SourceError, "extra") as caught:
                self.verify()
            self.assertNotIn(name, str(caught.exception))
            self.assertNotIn(str(self.source), str(caught.exception))
            if path.is_dir():
                path.rmdir()
            else:
                path.unlink()

    def test_marker_contents(self):
        (self.source / ".cargo-ok").write_bytes(b"")
        with self.assertRaises(SourceError):
            self.verify()

    def test_links_to_identical_content(self):
        for name in ["build.rs", "src", ".cargo-ok", ""]:
            path = self.source / name
            moved = self.source.parent / "moved"
            path.rename(moved)
            path.symlink_to(moved)
            with self.assertRaises(SourceError):
                self.verify()
            path.unlink()
            moved.rename(path)

    def test_external_hard_link(self):
        alias = self.source.parent / "alias"
        alias.hardlink_to(self.source / "build.rs")
        with self.assertRaises(SourceError):
            self.verify()

    def test_archive_identity_before_parsing(self):
        self.archive.write_bytes(b"not a crate")
        with self.assertRaisesRegex(SourceError, "digest"):
            self.verify()

    def test_dirty_claim(self):
        with self.assertRaisesRegex(SourceError, "revision"):
            self.verify(("fixture", False))

    def test_reject_ambiguous_or_escaping_archive_names(self):
        for name in ["fixture-1/build.rs", "wrong/lib.rs", "fixture-1/.cargo-ok",
                     "fixture-1/../escape", "fixture-1//lib.rs", "/absolute"]:
            with self.subTest(name=name):
                self.pack(tarfile.TarInfo(name))
                with self.assertRaises(SourceError):
                    self.verify()

    def test_reject_archive_symlink(self):
        link = tarfile.TarInfo("fixture-1/link")
        link.type = tarfile.SYMTYPE
        link.linkname = "build.rs"
        self.pack(link)
        with self.assertRaises(SourceError):
            self.verify()


if __name__ == "__main__":
    unittest.main()

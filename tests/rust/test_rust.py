"""Check that nothing but the pinned Rust can build the browser (ADR 251)."""
from hashlib import sha256
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crates

ROOT = Path(__file__).resolve().parents[2]
PINS = (ROOT / "tests/rust/pins.txt").read_text()
SHOW = '. tests/rust/env.sh && printf "%s\\n" "$BROWSER_RUST" "$CARGO_HOME" "${RUSTC-none}" "${RUSTUP_TOOLCHAIN-none}" "$(rustc -V)"'


def pinned(tool):
    return re.search(rf"^{tool} (.*)$", PINS, re.M)[1]


class ProjectRust(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = Path(temp.name) / "rust"
        (self.home / "bin").mkdir(parents=True)
        (self.home / "pins.txt").write_text(PINS)
        for tool in ("rustc", "cargo"):
            self.program(tool, pinned(tool))

    def program(self, tool, version):
        path = self.home / "bin" / tool
        path.write_text(f"#!/bin/sh\necho '{version}'\n")
        path.chmod(0o755)

    def run_shell(self, command=SHOW, **changes):
        env = {**os.environ, "BROWSER_RUST": str(self.home), **changes}
        return subprocess.run(["sh", "-c", command], cwd=ROOT, env=env, capture_output=True, text=True)

    def refused(self, command=SHOW, **changes):
        result = self.run_shell(command, **changes)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        return result.stderr

    def test_select_the_pinned_tools_and_drop_overrides(self):
        result = self.run_shell(RUSTC="/usr/bin/false", RUSTUP_TOOLCHAIN="1.88.0")
        self.assertEqual(result.stdout.splitlines(), [
            str(self.home), f"{self.home}/cargo", "none", "none", pinned("rustc"),
        ])

    def test_refuse_other_versions_and_missing_or_older_installs(self):
        self.program("rustc", "rustc 1.88.0 (6b00bc388 2025-06-23)")
        self.assertIn("not the pinned version", self.refused())
        self.program("rustc", pinned("rustc"))
        self.program("cargo", pinned("cargo") + " (other)")
        self.assertIn("project cargo", self.refused())
        self.program("cargo", pinned("cargo"))
        self.assertEqual(self.run_shell().returncode, 0)
        (self.home / "pins.txt").write_text(PINS.replace("sha256 ", "sha256 0", 1))
        self.assertIn("differs from its pins", self.refused())
        shutil.rmtree(self.home)
        self.assertIn("missing", self.refused())
        self.assertIn("absolute", self.refused(BROWSER_RUST="target/rust"))

    def test_make_stops_before_any_recipe(self):
        shutil.rmtree(self.home)
        errors = self.refused("make -n check")
        self.assertIn("No recipe may use another Rust", errors)

    def test_pins_cover_both_hosts_and_the_guest_once(self):
        rows = re.findall(r"^sha256 ([0-9a-f]{64}) (\S+)$", PINS, re.M)
        version = re.search(r"^release (\S+) \d{4}-\d\d-\d\d$", PINS, re.M)[1]
        expected = {f"rust-std-{version}-wasm32-unknown-unknown.tar.xz"}
        for host in ("aarch64-apple-darwin", "x86_64-unknown-linux-gnu"):
            expected |= {f"{part}-{version}-{host}.tar.xz"
                         for part in ("rustc", "cargo", "rust-std", "clippy", "rustfmt")}
        self.assertEqual({name for _, name in rows}, expected)
        self.assertEqual(len({digest for digest, _ in rows}), len(expected))
        self.assertEqual(len(PINS.splitlines()), len(expected) + 3)
        self.assertIn(f'rust-version = "{version}"\n', (ROOT / "Cargo.toml").read_text())

    def test_every_recipe_that_builds_selects_rust_first(self):
        # These run only below a recipe that already selected it, or in
        # private exports of older revisions that predate this file.
        inherited = {"tests/mac-crypto/prepare.sh", "tests/page-study/embed.sh",
                     "benchmarks/style-build.sh"}
        names = subprocess.check_output(["git", "ls-files", "*.sh"], cwd=ROOT, text=True).split()
        seen = set()
        for name in names:
            text = (ROOT / name).read_text()
            first = re.search(r"^[^#\n]*\b(?:cargo|rustc) ", text, re.M)
            if not first or name.startswith("tests/rust/"):
                continue
            if name in inherited:
                seen.add(name)
                continue
            self.assertIn("\n. tests/rust/env.sh\n", text[:first.start()], name)
        self.assertEqual(seen, inherited)

    def test_copy_only_locked_archives(self):
        old, new = self.home / "old", self.home / "new"
        lock = self.home / "Cargo.lock"
        cache = old / "cache" / crates.INDEX
        cache.mkdir(parents=True)
        (cache / "ab-1.0.0.crate").write_bytes(b"archive")
        (cache / "extra-1.0.0.crate").write_bytes(b"not locked")
        row = '[[package]]\nname = "ab"\nversion = "1.0.0"\nsource = "%s"\nchecksum = "%s"\n'
        lock.write_text(row % (crates.SOURCE, sha256(b"archive").hexdigest()))
        crates.main(lock, old, new)
        files = [p.relative_to(new).as_posix() for p in new.rglob("*") if p.is_file()]
        self.assertEqual(files, [f"cache/{crates.INDEX}/ab-1.0.0.crate"])
        lock.write_text(row % (crates.SOURCE, "0" * 64))
        with self.assertRaises(SystemExit):
            crates.main(lock, old, new)


if __name__ == "__main__":
    unittest.main()

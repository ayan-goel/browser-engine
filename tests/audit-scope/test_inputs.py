"""Synthetic Rust and GCC dep-info controls for the Linux replay."""
from pathlib import Path
from shlex import join
from tempfile import TemporaryDirectory
import unittest

from inputs import InputError, dependencies, generated_ir, native_inputs, package_inputs, summary


def native_fixture(out):
    (out / "core.o").touch()
    (out / "core.d").write_text("core.o: /pkg/a.S")
    probe = out / "flag_check.c"
    probe.write_bytes(b"int main(void) { return 0; }")
    (out / "flag_check.d").write_text("flag_check: " + join([str(probe)]))
    return probe


class CompilerInputs(unittest.TestCase):
    def test_only_first_target(self):
        text = "lib.d: /src/lib.rs /src/data\n\n/src/lib.rs:\n# env-dep:KEY=value\n"
        self.assertEqual(dependencies(text), [Path("/src/lib.rs"), Path("/src/data")])

    def test_continued_gcc_headers(self):
        text = "native.o: \\\n /src/core.S \\\n /src/include/core.h\n"
        self.assertEqual(dependencies(text), [Path("/src/core.S"), Path("/src/include/core.h")])

    def test_malformed(self):
        for line in ["", "no target", "object: ", "object: \\"]:
            with self.subTest(line=line), self.assertRaises(InputError):
                dependencies(line)

    def test_native_probe_and_object_pairing(self):
        with TemporaryDirectory(prefix="audit-native-test-") as temp:
            out = Path(temp)
            probe = native_fixture(out)
            self.assertEqual(list(native_inputs(out)), [Path("/pkg/a.S")])
            (out / "core.d").unlink()
            with self.assertRaisesRegex(InputError, "disagree"):
                list(native_inputs(out))
            probe.write_bytes(b"changed")
            with self.assertRaisesRegex(InputError, "probe"):
                list(native_inputs(out))

    def test_generated_files_require_exact_membership(self):
        with TemporaryDirectory(prefix="audit-ir-test-") as temp:
            out = Path(temp)
            names = ["op.rs", "op_code.rs", "encode.rs", "decode.rs"]
            paths = {out / name for name in names}
            for path in paths:
                path.touch()
            self.assertEqual(generated_ir(out, paths), paths)
            with self.assertRaises(InputError):
                generated_ir(out, paths - {out / "op.rs"})
            (out / "extra.rs").touch()
            with self.assertRaises(InputError):
                generated_ir(out, paths)

    def test_summary_detects_changed_codegen_and_equal_count_substitution(self):
        with TemporaryDirectory(prefix="audit-build-test-") as temp:
            debug = Path(temp)
            native = debug / "build/ring-1/out"
            ir = debug / "build/wasmi_ir-1/out"
            for directory in [native, ir, debug / "deps"]:
                directory.mkdir(parents=True)
            for name in ["broker", "resources", "inflate", "transport", "tls", "isolator"]:
                dep = debug / f"deps/{name}.d"
                dep.write_text(f"lib: crates/{name}/src/lib.rs")
            generated = [ir / name for name in ["op.rs", "op_code.rs", "encode.rs", "decode.rs"]]
            for file in generated:
                file.touch()
            (debug / "deps/ir.d").write_text("ir: /pkg/lib.rs " + join(map(str, generated)))
            native_fixture(native)
            files = {Path("/pkg"): {Path("lib.rs"), Path("a.S"), Path("b.S")}}
            before = summary(debug, files)
            generated[0].write_bytes(b"changed")
            self.assertNotEqual(summary(debug, files)[2:], before[2:])
            (native / "core.d").write_text("core.o: /pkg/b.S")
            self.assertNotEqual(summary(debug, files)[1], before[1])

    def test_only_verified_paths(self):
        verified = {Path("/cache/ring"): {Path("build.rs"), Path("crypto/core.c")}}
        files = [Path("/cache/ring/build.rs"), Path("/cache/ring/crypto/core.c")]
        self.assertEqual(package_inputs(files, verified), {"ring/build.rs", "ring/crypto/core.c"})
        for name in ["/other/ring/build.rs", "/cache/ring/extra", "/cache/ring/.cargo-ok"]:
            with self.subTest(name=name), self.assertRaises(InputError) as caught:
                package_inputs(files + [Path(name)], verified)
            self.assertNotIn(name, str(caught.exception))


if __name__ == "__main__":
    unittest.main()

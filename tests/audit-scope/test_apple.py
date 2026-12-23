"""Portable negative controls for the Apple release evidence."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from apple_flags import GUEST, MEMORY, REMAP, clang_flags, release_flags, rust_units
from apple_inputs import native_rows, sanitized_digest, summary
from inputs import InputError


class AppleInputs(unittest.TestCase):
    def test_release_flags(self):
        flags = ["-C", "opt-level=3", "-C", "embed-bitcode=no",
                 "-C", "metadata=0123456789abcdef", "-C", "extra-filename=-0123456789abcdef",
                 "-C", "strip=debuginfo"]
        for change in [flags[2:], [*flags, "-g"], [*flags, "-O"], [*flags, "-Copt-level=0"],
                       [*flags, "--target", "other"],
                       [*flags, "-C", "debug-assertions=yes"]]:
            with self.subTest(change=change), self.assertRaises(InputError):
                release_flags(change)
        release_flags(flags)

    def test_guest_module_keeps_fixed_output_name_and_memory(self):
        flags = ["--target", GUEST, REMAP, "-C", "opt-level=3", "-C", "embed-bitcode=no",
                 "-C", "metadata=0123456789abcdef", "-C", "strip=debuginfo", "-C", MEMORY]
        release_flags(flags, guest=True, module=True)
        with self.assertRaises(InputError):
            release_flags(flags[:-2], guest=True, module=True)

    def test_rust_unit_selection(self):
        line = ("Running `rustc --crate-name broker --crate-type lib -C opt-level=3 "
                "-C embed-bitcode=no -C metadata=0123456789abcdef "
                "-C extra-filename=-0123456789abcdef -C strip=debuginfo`")
        self.assertEqual(rust_units(line, False), ["broker lib -"])
        for change in ["", line.replace("3 ", "1 "), line + "\n" + line,
                       line.replace("lib ", "lib --cfg '/local/path' ")]:
            with self.subTest(change=change), self.assertRaises(InputError):
                rust_units(change, False)

    def test_reject_embedded_paths(self):
        with self.assertRaises(InputError):
            sanitized_digest(b"prefix/Users/synthetic/file", [])
        with self.assertRaises(InputError):
            sanitized_digest(b"prefix/build/test", [Path("/build")])

    def test_changed_ir_and_embedded_guest(self):
        with TemporaryDirectory() as temp:
            target = Path(temp)
            release = target / "release"
            ir = release / "build/wasmi_ir-1/out"
            out = release / "build/ring-1/out"
            guest = target / GUEST / "release/render_module.wasm"
            for folder in [ir, out, release / "deps", guest.parent]:
                folder.mkdir(parents=True)
            guest.write_bytes(b"wasm")
            for name in ["broker", "resources", "inflate", "transport", "tls", "isolator"]:
                dep = release / "deps" / f"{name}-1.d"
                extra = f" {guest}" if name == "isolator" else ""
                dep.write_text(f"lib: crates/{name}/src/lib.rs{extra}")
            files = [ir / name for name in ["decode.rs", "encode.rs", "op.rs", "op_code.rs"]]
            for file in files:
                file.touch()
            (release / "deps/ir.d").write_text("ir: /pkg/lib.rs " + " ".join(map(str, files)))
            root = target / "ring-0.17.14"
            obj = out / "a.o"
            obj.write_bytes(bytes.fromhex("cffaedfe 0c000001 00000000 01000000"))
            sdk = target / "SDKSettings.json"
            (out / "a.d").write_text(f"{obj}: {sdk} {root}/a.c")
            command = [*clang_flags(root, []), "-o", str(obj), "-c", str(root / "a.c")]
            lines = ["[ring 0.17.14] running: " + " ".join(command)]
            verified = {Path("/pkg"): {Path("lib.rs")}, root: {Path("a.c")}}

            def rows():
                return summary(target, verified, sdk, lines, [])

            before = rows()
            for file in [*files, guest]:
                with self.subTest(name=file.name):
                    original = file.read_bytes()
                    file.write_bytes(b"changed")
                    self.assertNotEqual(before, rows())
                    file.write_bytes(original)
            (release / "deps/isolator-1.d").write_text("lib: crates/isolator/src/lib.rs")
            with self.assertRaisesRegex(InputError, "guest"):
                rows()

    def test_native_identity(self):
        with TemporaryDirectory() as temp:
            out = Path(temp)
            root = out / "ring-0.17.14"
            files = {root: {Path("a.c"), Path("b.S")}}
            sdk = out / "SDKSettings.json"
            flags = clang_flags(root, ["-MMD"])
            lines = []
            for name in ("a.c", "b.S"):
                obj = out / (name[0] + ".o")
                header = bytes.fromhex("cffaedfe 0c000001 00000000 01000000")
                obj.write_bytes(header + name.encode())
                args = [*flags, "-o", str(obj), "-c", str(root / name)]
                lines.append("[ring 0.17.14] running: " + " ".join(args))
                obj.with_suffix(".d").write_text(f"{obj}: {sdk} {root / name}\n")

            def rows():
                return native_rows(out, files, sdk, lines, ["-MMD"])

            before = rows()
            for changed in [lines[0].replace("-O3", "-O2"), lines[1], ""]:
                original, lines[0] = lines[0], changed
                with self.assertRaises(InputError):
                    rows()
                lines[0] = original
            self.assertNotIn(temp, str(before))
            dep = out / "a.d"
            original = dep.read_text()
            dep.write_text(original.replace("SDKSettings.json", "other.json"))
            with self.assertRaises(InputError):
                rows()
            dep.write_text(original)
            (out / "a.o").write_bytes(b"not an object")
            with self.assertRaises(InputError):
                rows()
            (out / "a.o").write_bytes(header + b"changed")
            self.assertNotEqual(rows(), before)
            (out / "a.d").write_text(f"{out / 'a.o'}: {sdk} {root / 'b.S'}\n")
            with self.assertRaises(InputError):
                rows()
            (out / "a.d").write_text(f"{out / 'b.o'}: {sdk} {root / 'a.c'}\n")
            with self.assertRaises(InputError):
                rows()


if __name__ == "__main__":
    unittest.main()

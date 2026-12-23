"""Portable negative controls for the local artifact report."""
import unittest

from artifacts import artifact, direct_links


class Artifacts(unittest.TestCase):
    def test_load_paths(self):
        name = "/usr/lib/libSystem.B.dylib"
        suffix = " (compatibility version 1.0.0, current version 1.0.0)"
        private = "/private/tmp/example/Fake:"
        self.assertEqual(direct_links(private + "\n\t" + name + suffix), [name])
        for path in ["/private/tmp/extra", "@rpath/libOrigin.dylib", "/usr/lib/../outside",
                     "/System/Library/Frameworks/WebKit.framework/WebKit", "", "/usr/lib/a\nb"]:
            with self.subTest(path=path):
                with self.assertRaises(ValueError):
                    direct_links(private + "\n\t" + path + suffix)
        with self.assertRaises(ValueError):
            direct_links(private)

    def test_exact_guest_only_in_raster(self):
        guest = b"\0asm\x01\0\0\0" + b"x" * 12
        data = b"code" + guest + b"other"
        result = artifact("Raster", "arm64", data, guest)
        self.assertEqual(result["bytes"], len(data))
        self.assertEqual(len(result["sha256"]), 64)
        for role, arch, binary in [
            ("Browser", "arm64", data), ("Broker", "arm64", data),
            ("Raster", "arm64", data + guest), ("Raster", "arm64", data[:8]),
            ("Raster", "arm64 x86_64", data), ("unknown", "arm64", b"code"),
            ("Launcher", "arm64", b"")
        ]:
            with self.subTest(role=role, arch=arch), self.assertRaises(ValueError):
                artifact(role, arch, binary, guest)

    def test_wrong_guest_format(self):
        for guest in [b"", b"\0asm", b"\0asm\x02\0\0\0"]:
            with self.assertRaises(ValueError):
                artifact("Raster", "arm64", b"code" + guest, guest)


if __name__ == "__main__":
    unittest.main()

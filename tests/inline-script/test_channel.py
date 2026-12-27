"""Portable checks of the signed study driver. No worker runs here."""
import os
import time
import unittest

from channel import Binding, CheckError, expect, read


class Checks(unittest.TestCase):
    def test_layout_matches_rust_and_keeps_frame_length_separate(self):
        binding = Binding(7, 29, 3)
        self.assertEqual(len(binding.ready()), 40)
        self.assertEqual(binding.ready()[:4], b"BJR1")
        self.assertEqual(binding.ready()[4:12], (1).to_bytes(8, "little"))
        self.assertEqual(binding.ready()[12:20], (7).to_bytes(8, "little"))
        self.assertEqual(binding.ready()[20:28], (1).to_bytes(8, "little"))
        self.assertEqual(binding.ready()[28:32], (29).to_bytes(4, "little"))
        self.assertEqual(binding.ready()[37:], bytes([3, 0, 0]))
        self.assertEqual(binding.opening(), b"BJO1" + binding.ready()[4:])
        self.assertEqual(binding.frame()[28:32], binding.size.to_bytes(4, "little"))
        self.assertEqual(binding.frame()[:4], b"BJF1")

    def test_wrong_fields_do_not_get_reported_as_page_data(self):
        for expected in (Binding(1, 5, 0).ready(), Binding(1, 5, 0).frame()):
            for offset in range(40):
                data = bytearray(expected)
                data[offset] ^= 1
                with self.assertRaisesRegex(CheckError, "^header mismatch$"):
                    expect(data, expected)

    def test_short_read_and_deadline_are_terminal(self):
        r, w = os.pipe()
        with os.fdopen(r, "rb", 0) as stream:
            with os.fdopen(w, "wb", 0) as writer:
                writer.write(b"abc")
                self.assertEqual(read(stream, 3, time.monotonic() + 2), b"abc")
                with self.assertRaises(TimeoutError):
                    read(stream, 1, time.monotonic() - 1)
            with self.assertRaises(EOFError):
                read(stream, 1, time.monotonic() + 2)


if __name__ == "__main__":
    unittest.main()

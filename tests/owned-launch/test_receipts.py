"""Synthetic transcripts only. These controls never launch a process."""
import unittest

from receipts import validate


GOOD = """hello-a 0 AR exit 0 0 1300 1048576
hello-b 0 BR exit 0 0 1100 2097152
changed-hash -67050 - signal 9 0 0 0
wrong-id -67050 - signal 9 0 10 1024
cooperative 0 AR signal 15 12 800 524288
resistant 0 AR signal 9 250 800 524288
"""


class Receipts(unittest.TestCase):
    def test_complete(self):
        validate(GOOD)

    def test_incomplete_or_extra(self):
        for text in ("", GOOD.split("\n", 1)[1], GOOD + GOOD, GOOD.rstrip()[:-6] + "x"):
            with self.assertRaises(ValueError):
                validate(text)

    def test_changed_evidence(self):
        for old, new in (
            ("BR", "AR"),
            ("0 AR", "0 ARR"),
            ("exit 0", "signal 0"),
            ("-67050", "-67062"),
            ("- signal", "B signal"),
            ("wrong-id", "changed-hash"),
            ("15 12", "9 12"),
            ("15 12", "15 251"),
            ("9 250", "9 249"),
            ("9 250", "9 5001"),
            ("1300", "0"),
            ("1300", "3000001"),
            ("1048576", "0"),
            ("1048576", "268435457"),
        ):
            with self.subTest(old=old, new=new), self.assertRaises(ValueError):
                validate(GOOD.replace(old, new, 1))

    def test_at_limits(self):
        validate(GOOD.replace("1300 1048576", "3000000 268435456").replace("15 12", "15 250"))


if __name__ == "__main__":
    unittest.main()

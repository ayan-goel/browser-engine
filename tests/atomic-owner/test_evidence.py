"""Portable controls use synthetic build and wait records only."""
import unittest

from evidence import check_imports, check_transcript


IMPORTS = "__exit\n_alarm\n_close\n_pause\n_signal\n_write\n"
RECORDS = """preflight rejected hash and role
full 8 exit 0 0 160 1048576
stop 4 signal 15 12 170 1048576
resistant 4 signal 9 250 180 1048576
"""


class Evidence(unittest.TestCase):
    def test_child_object(self):
        check_imports(IMPORTS)
        for symbols in ("", IMPORTS + "_execve\n", IMPORTS.replace("_pause", "_malloc")):
            with self.subTest(symbols=symbols), self.assertRaises(ValueError):
                check_imports(symbols)

    def test_complete(self):
        check_transcript(RECORDS)
        check_transcript(RECORDS.replace("160 1048576", "3000000 268435456")
                         .replace("15 12", "15 250"))

    def test_missing_or_extra(self):
        for text in ("", RECORDS.split("\n", 1)[1], RECORDS + RECORDS, RECORDS.rstrip()):
            with self.assertRaises(ValueError):
                check_transcript(text)

    def test_unacceptable_evidence(self):
        for old, new in (
            ("full 8", "full 4"),
            ("exit 0", "signal 9"),
            ("signal 15", "exit 15"),
            ("15 12", "15 251"),
            ("resistant 4", "stop 4"),
            ("resistant 4", "resistant 8"),
            ("9 250", "15 250"),
            ("9 250", "9 249"),
            ("9 250", "9 5000"),
            ("160", "0"),
            ("160", "3000001"),
            ("160", "+160"),
            ("1048576", "0"),
            ("1048576", "268435457"),
        ):
            with self.subTest(old=old, new=new), self.assertRaises(ValueError):
                check_transcript(RECORDS.replace(old, new, 1))


if __name__ == "__main__":
    unittest.main()

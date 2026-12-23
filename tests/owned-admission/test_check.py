import unittest

from check import verify


ROWS = """early none HE 0 0 0 0 0 5 200
partial-job 0 HD 0 0 0 0 0 5 200
wrong-role -67050 HE 0 0 0 0 0 5 200
wrong-hash -67050 HE 0 0 0 0 0 5 200
stale 0 HD 0 0 0 0 0 5 200
foreign 0 HD 0 0 0 0 0 5 200
malformed 0 HD 0 0 0 0 0 5 200
truncated 0 HD 0 0 0 0 0 5 200
late 0 HL 0 0 0 0 0 5 200
repeat 0 HGD 0 0 0 0 0 5 200
revoke 0 HGR 0 0 0 0 0 5 200
timeout 0 HGT 0 0 0 0 0 5 200
release 0 HGY 0 1 1 1 0 3000000 268435456""".splitlines()


class Receipts(unittest.TestCase):
    def test_complete(self):
        verify(ROWS)

    def test_order_and_completeness(self):
        for rows in (ROWS[1:], ROWS[:-1], ROWS + ROWS[:1], ROWS[::-1]):
            with self.assertRaises(ValueError):
                verify(rows)

    def test_evidence(self):
        for i, row in enumerate(ROWS):
            for field, value in enumerate(("other", "1", "HG", "1", "2", "2", "2", "1", "0", "0")):
                fields = row.split()
                fields[field] = value
                with self.subTest(case=i, column=field), self.assertRaises(ValueError):
                    verify(ROWS[:i] + [" ".join(fields)] + ROWS[i + 1:])

    def test_limits(self):
        for cpu, peak in ((3000001, 1), (1, 268435457)):
            with self.assertRaises(ValueError):
                verify([f"early none HE 0 0 0 0 0 {cpu} {peak}"] + ROWS[1:])


if __name__ == "__main__":
    unittest.main()

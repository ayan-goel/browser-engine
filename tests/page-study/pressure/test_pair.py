"""Failure cases for the fixed pair. No launch services or privileges needed."""
import os
import time
import unittest
from types import SimpleNamespace

from pair import aggregate, at_barrier, receive


class PairChecks(unittest.TestCase):
    def setUp(self):
        self.first = (1, 2, 3, 4, 5)
        self.second = (6, 7, 8, 9, 10)
        self.complete = (11, 101, 201, 301, 14_772_066, 29_537_668)
        self.cancelled = (0, 102, 202, 302, 17_238, 33_185)

    def test_independent_owners(self):
        at_barrier([1, 6], [self.first, self.second])
        for ids in [[], [self.first], [self.first, self.first],
                    [self.second, self.first], [self.first, (6, 7, 8, 9, 0)],
                    [self.first, (6, 7, 8, 9, 4)]]:
            with self.assertRaises(ValueError):
                at_barrier([1, 6], ids)

    def test_fixed_pair(self):
        self.assertEqual(aggregate([self.complete, self.cancelled], True, set(range(1, 11))),
                         (203, 403, 603, 14_789_304, 29_570_853))
        for pair in [[self.complete], [self.complete, self.complete],
                     [self.cancelled, self.complete], [self.complete, self.cancelled, self.cancelled]]:
            with self.assertRaises(ValueError):
                aggregate(pair, True, set())

    def test_complete_pair_keeps_individual_limits(self):
        seen = set(range(1, 11))
        for delta in [-1, 0, 1]:
            row = (12, 3_000_000 + delta, (512 << 20) + delta, (256 << 20) + delta,
                   14_772_066, 29_537_668)
            if delta > 0:
                with self.assertRaises(ValueError):
                    aggregate([self.complete, row], False, seen)
            else:
                totals = aggregate([self.complete, row], False, seen)
                self.assertEqual(totals[-2:], (29_544_132, 59_075_336))
        with self.assertRaises(ValueError):
            aggregate([self.complete, self.complete], False, seen)

    def test_barrier_messages(self):
        for message in [b"ready 1 2", b"complete 1 2 3 4 5\n", b"ready 1_0 2 3 4 5\n",
                        b"ready 1 2 3 4 5 " + b"0" * 160 + b"\n"]:
            reader, writer = os.pipe()
            with os.fdopen(reader, "rb") as pipe:
                with os.fdopen(writer, "wb") as send:
                    send.write(message)
                with self.assertRaises(ValueError):
                    receive(SimpleNamespace(stdout=pipe), "ready", time.monotonic() + 1)
        # An already expired deadline is deterministic even on an idle host.
        with self.assertRaises(TimeoutError):
            receive(None, "ready", time.monotonic() - 1)

    def test_reject_missing_excess_and_reused_process(self):
        for slot, bad in enumerate([5, 3_000_001, (512 << 20) + 1, (256 << 20) + 1,
                                    14_772_065, 29_537_669]):
            for value in [bad, 0, -1]:
                invalid = list(self.complete)
                invalid[slot] = value
                with self.assertRaises(ValueError):
                    aggregate([invalid, self.cancelled], True, set(range(1, 11)))


if __name__ == "__main__":
    unittest.main()

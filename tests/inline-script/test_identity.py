"""The gate receives a ready child and a trusted path, never page input."""
from pathlib import Path
import subprocess
import time
import unittest
from unittest.mock import patch

from channel import Binding, CheckError, exchange
from native import worker_hash


class IdentityTests(unittest.TestCase):
    def test_only_one_canonical_hash_can_be_sealed(self):
        field = "CDHash=" + "a7" * 20
        self.assertEqual(worker_hash(["Identifier=x", field]), field[7:])
        for fields in ([], [field, field], [field, "CDHash="], [field + "0"],
                       [field[:-1]], [field.upper().replace("CDHASH", "CDHash")],
                       ["CDHash=" + "0" * 40], [field[:-1] + "g"]):
            with self.assertRaises(CheckError):
                worker_hash(fields)

    def attempt(self, code, mode="match", *, expired=False):
        # Substitute only process and pipe operations. Use the actual path
        # from readiness to the write so an ignored refusal fails here.
        with patch("channel.subprocess.Popen") as launch, patch("channel.read") as read, \
                patch("channel.os.write") as write, patch("channel.subprocess.run") as verify:
            child = launch.return_value
            child.pid = 83
            child.wait.return_value = 18
            read.side_effect = [Binding(2, 6, 0).ready(), EOFError, EOFError]
            if code is None:
                verify.side_effect = subprocess.TimeoutExpired("check", 5)
            else:
                verify.return_value = subprocess.CompletedProcess([], code)
            if expired:
                start = time.monotonic()
                clock = patch("channel.time.monotonic", side_effect=[start, start, start + 6])
                clock.start()
                self.addCleanup(clock.stop)
            try:
                exchange(Path("/study/worker"), Path("/study/check"), 2, "sample", requirement=mode)
            finally:
                write.assert_not_called()
                child.wait.assert_called()
                verify.assert_called_once()
                self.assertEqual(verify.call_args.args[0], [Path("/study/check"), "83", mode])

    def test_only_a_specific_rejection_counts_for_negative_controls(self):
        for mode in ("wrong-role", "wrong-hash"):
            self.attempt(42, mode)
            for code in (0, 1, -9):
                with self.assertRaises(CheckError):
                    self.attempt(code, mode)

    def test_lost_reader_requires_its_own_status_with_the_request_still_open(self):
        for status in (19, 17, 18, -9, 0):
            with self.subTest(status=status), patch("channel.subprocess.Popen") as launch, \
                    patch("channel.read") as read, patch("channel.os.write") as write, \
                    patch("channel.subprocess.run") as verify:
                child = launch.return_value
                child.pid = 83
                verify.return_value = subprocess.CompletedProcess([], 0)
                read.side_effect = [Binding(2, 6, 0).ready(), EOFError]

                def wait(**options):
                    child.stdout.close.assert_called()
                    child.stdin.close.assert_not_called()
                    return status

                child.wait.side_effect = wait
                args = (Path("/study/worker"), Path("/study/check"), 2, "sample")
                if status == 19:
                    self.assertIsNone(exchange(*args, disconnect=True))
                else:
                    with self.assertRaises(CheckError):
                        exchange(*args, disconnect=True)
                write.assert_not_called()
                child.kill.assert_not_called()
                verify.assert_called_once()

    def test_a_missing_or_late_match_withholds_the_opening(self):
        for code in (42, 1, -9):
            with self.assertRaises(CheckError):
                self.attempt(code)
        with self.assertRaises(subprocess.TimeoutExpired):
            self.attempt(None)
        with self.assertRaises(TimeoutError):
            self.attempt(0, expired=True)


if __name__ == "__main__":
    unittest.main()

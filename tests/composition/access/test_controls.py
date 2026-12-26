"""Fail closed on missing roles, stale fixtures and ambiguous outcomes."""
from pathlib import Path
import socket
import tempfile
import unittest
from unittest.mock import patch

from controls import check_artifact, check_owner, check_receipt, quiet, snapshot


class Controls(unittest.TestCase):
    def test_instrumentation(self):
        symbols = {b"_socket", b"_bind", b"_connect"}
        guard = b"CompositionAccessRoot"
        for role in ("Browser", "Broker", "Launcher", "Raster", "Controlled"):
            swift = role in {"Browser", "Broker", "Launcher"}
            check_artifact(role, symbols, guard if swift else b"", True)
            check_artifact(role, set(), b"", False)
            for name in symbols:
                with self.assertRaises(ValueError):
                    check_artifact(role, symbols - {name}, guard, True)
            if swift:
                with self.assertRaises(ValueError):
                    check_artifact(role, symbols, b"", True)
                with self.assertRaises(ValueError):
                    check_artifact(role, set(), guard, False)
            if role in {"Browser", "Broker"}:
                check_artifact(role, symbols, b"", False)
            else:
                with self.assertRaises(ValueError):
                    check_artifact(role, symbols, b"", False)

    def test_owner(self):
        owner = {b"_posix_spawn", b"_posix_spawnattr_setpgroup", b"_kevent", b"_kill", b"_wait4",
                 b"_SecCodeCopyGuestWithAttributes", b"_SecCodeCheckValidity"}
        check_owner(owner | {b"_getrusage"})
        weaker = [owner - {name} for name in owner]
        for symbols in weaker + [owner | {name} for name in (
                b"_waitid", b"_proc_pidinfo", b"_$sSo6NSTaskC17launchRequirement")]:
            with self.assertRaises(ValueError):
                check_owner(symbols)

    def test_receipt(self):
        success = (b"Rejected a mismatched scan and a skipped broker operation\n"
                   b"Two signed windows matched 2097152 RGBA bytes, final URL, title and one omitted image\n"
                   b"Signed session preserved failures, rejected a stopped reply, enforced style policy and restored Back\n")
        check_receipt(0, success)
        for code, output in [(-9, success), (1, success), (0, b""), (0, success * 2),
                             (0, success.split(b"\n", 1)[1]), (0, success[:-1])]:
            with self.assertRaises(ValueError):
                check_receipt(code, output)

    def test_changed_fixture(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "profile").mkdir()
            (root / "document").touch()
            history = root / "profile/history"
            history.touch()
            original = snapshot(root)
            self.assertEqual(original, snapshot(root))
            history.write_bytes(b"x")
            self.assertNotEqual(original, snapshot(root))
            history.unlink()
            history.symlink_to(root / "document")
            self.assertNotEqual(original, snapshot(root))

    def test_connection_becomes_readable_after_connect_returns(self):
        listener = object()

        def delayed(read, write, errors, timeout):
            # Model a handshake queued 1 ms after the client returns. A real
            # sleep would make the outcome depend on host scheduling.
            self.assertEqual(read, [listener])
            return (read if timeout >= 0.001 else [], [], [])

        with patch("controls.select.select", side_effect=delayed) as observe:
            with self.assertRaisesRegex(ValueError, "Unexpected connection"):
                quiet(listener)
            observe.assert_called_once_with([listener], [], [], 0.05)

    def test_extra_connection(self):
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            listener.listen()
            quiet(listener)
            with socket.create_connection(listener.getsockname(), timeout=2):
                with self.assertRaises(ValueError):
                    quiet(listener)


if __name__ == "__main__":
    unittest.main()

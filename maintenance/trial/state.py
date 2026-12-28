"""One private, serialized record keeps the refresh limit across restarts.

The latest fetched CT schema and policy may lie beside it for a person to
read. They are review material only. No decision here ever reads them back.
"""
import fcntl
import json
import os
import secrets
import stat


class Refused(ValueError):
    pass


# Two snapshots of three 4 MiB inputs fit after base64 encoding. Allow
# a bounded envelope for verification metadata and the rollback record.
MAX_RECORD = 34 << 20
RECORD = "record.json"
# Fetched files a person compares by eye, by target name.
KEPT = {"schema": "schema.json", "apple_policy": "apple_policy.md"}
MAX_KEPT = 4 << 20
DAY = 86400


def check(fd, mode):
    meta = os.fstat(fd)
    if meta.st_uid != os.getuid() or meta.st_mode != mode:
        raise Refused("unexpected owner, type or permissions")
    if mode == (stat.S_IFREG | 0o600) and meta.st_nlink != 1:
        raise Refused("linked state file")


def unique(items):
    result = dict(items)
    if len(result) != len(items):
        raise Refused("duplicate field")
    return result


class Store:
    def __init__(self, folder):
        self.folder = folder
        self.reserved = False

    def __enter__(self):
        created = False
        try:
            self.folder.mkdir(mode=0o700)
            created = True
        except FileExistsError:
            pass
        self.fd = os.open(self.folder, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            check(self.fd, stat.S_IFDIR | 0o700)
            # Lock the directory because atomic replacement changes the file
            # inode. Contention must never trigger another network attempt.
            try:
                fcntl.flock(self.fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise Refused("another refresh owns the directory") from error
            self.reserved = False
            self.last, self.snapshots = (0, []) if created else self._read()
            return self
        except BaseException:
            os.close(self.fd)
            raise

    def __exit__(self, *_):
        os.close(self.fd)

    def _read(self):
        # Losing a previous record must not silently reset the daily limit.
        names = set(os.listdir(self.fd))
        kept = names & set(KEPT.values())
        if names - kept != {RECORD}:
            raise Refused("missing record or interrupted write")
        for name in sorted(kept):
            # Refuse a linked or shared copy, though only a person reads it.
            self._open(name, MAX_KEPT)
        raw = self._open(RECORD, MAX_RECORD)
        data = json.loads(raw, object_pairs_hook=unique)
        if (not isinstance(data, dict) or set(data) != {"attempt", "snapshots"}
                or type(data["attempt"]) is not int or data["attempt"] <= 0
                or not isinstance(data["snapshots"], list) or len(data["snapshots"]) > 2
                or not all(isinstance(item, dict) for item in data["snapshots"])):
            raise Refused("invalid record")
        return data["attempt"], data["snapshots"]

    def _open(self, name, limit):
        try:
            fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=self.fd)
        except OSError as error:
            raise Refused("unavailable record") from error
        with os.fdopen(fd, "rb") as file:
            check(fd, stat.S_IFREG | 0o600)
            raw = file.read(limit + 1)
        if len(raw) > limit:
            raise Refused("oversized record")
        return raw

    def _commit(self, at, snapshots, before_replace=None):
        raw = json.dumps({"attempt": at, "snapshots": snapshots}, sort_keys=True,
                         separators=(",", ":"), allow_nan=False).encode("ascii")
        if len(raw) > MAX_RECORD:
            raise Refused("oversized record")
        self._write(RECORD, raw, before_replace)
        self.last, self.snapshots = at, snapshots

    def _write(self, target, raw, before_replace=None):
        name = ".writing-" + secrets.token_hex(12)
        fd = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=self.fd)
        try:
            with os.fdopen(fd, "wb") as file:
                check(fd, stat.S_IFREG | 0o600)
                file.write(raw)
                file.flush()
                os.fsync(fd)
            # Verification, encoding and sync can cross signed expiry.
            # A failed last check removes the candidate, preserving the
            # existing snapshots and the charged daily attempt.
            if before_replace is not None:
                before_replace()
            os.replace(name, target, src_dir_fd=self.fd, dst_dir_fd=self.fd)
        except BaseException:
            os.unlink(name, dir_fd=self.fd)
            raise
        os.fsync(self.fd)

    def keep(self, key, raw):
        """Keep the exact fetched bytes for review, and only the latest ones.

        INVARIANT: a kept file approves nothing. Refresh and restore compare
        digests with a person's review and never open these for a decision.
        """
        if not self.reserved or type(raw) is not bytes or not 0 < len(raw) <= MAX_KEPT:
            raise Refused("no reservation or invalid review file")
        self._write(KEPT[key], raw)

    def kept(self, key):
        return self._open(KEPT[key], MAX_KEPT)

    def reserve(self, now):
        # A failed download still consumes the interval. Charge it before
        # the first DNS question and preserve both prior verified snapshots.
        if type(now) is not int or now < self.last + DAY or self.reserved:
            raise Refused("clock rollback or daily limit")
        self._commit(now, self.snapshots)
        self.reserved = True

    def reserve_m01_retry(self, now):
        # ADR 302: the only spacing waiver is tied to the rejected record
        # at 2026-12-28 04:04:18 UTC. Replace it under the same directory
        # lock before DNS, so any failure or restart consumes the waiver.
        if (self.last != 1798430658 or self.snapshots or self.reserved
                or type(now) is not int or not self.last < now < self.last + DAY):
            raise Refused("not the approved failed attempt")
        self._commit(now, [])
        self.reserved = True

    def replace(self, verified, before_replace):
        if not self.reserved or not callable(before_replace):
            raise Refused("no reservation")
        self._commit(self.last, [verified] + self.snapshots[:1], before_replace)
        self.reserved = False

"""Match a quiescent Cargo registry source directory to its reviewed archive."""
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import stat
import tarfile


class SourceError(ValueError):
    """Diagnostics omit cache paths, unexpected names and file contents."""


def archive_files(archive, package, digest):
    if not stat.S_ISREG(archive.lstat().st_mode):
        raise SourceError("expected a regular archive")
    # INVARIANT: Parse the same bytes whose digest matched the reviewed lock.
    # The current archives are small. Never extract a member to disk.
    data = archive.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise SourceError("archive digest mismatch")
    files = {}
    with tarfile.open(fileobj=BytesIO(data), mode="r:gz") as crate:
        for member in crate:
            prefix, _, name = member.name.partition("/")
            path = Path(name)
            if (prefix != package or not member.isfile() or path.is_absolute()
                    or not path.parts or ".." in path.parts or path.as_posix() != name
                    or path in files or path == Path(".cargo-ok")):
                raise SourceError("unexpected archive member")
            files[path] = crate.extractfile(member).read()
    return files


def compare_directory(source, files):
    # ring changes its native build if even an empty .git directory appears.
    # Walk expected directories only and reject links before opening a file.
    directories = {parent for path in files for parent in path.parents}
    pending = [Path(".")]
    seen = set()
    while pending:
        parent = pending.pop()
        directory = source / parent
        if not stat.S_ISDIR(directory.lstat().st_mode):
            raise SourceError("expected a source directory")
        for entry in directory.iterdir():
            path = parent / entry.name
            if path in directories:
                pending.append(path)
            elif path in files:
                info = entry.lstat()
                expected = files[path]
                # A second hard link allows changes through another name.
                if (not stat.S_ISREG(info.st_mode) or info.st_nlink != 1
                        or info.st_size != len(expected) or entry.read_bytes() != expected):
                    raise SourceError("changed source file")
                seen.add(path)
            else:
                raise SourceError("extra source entry")
    if seen != files.keys():
        raise SourceError("missing source file")


def verify_source(source, archive, package, digest, revision=None):
    try:
        if source.name != package or archive.name != package + ".crate":
            raise SourceError("unexpected package location")
        files = archive_files(archive, package, digest)
        if revision:
            git = json.loads(files[Path(".cargo_vcs_info.json")])["git"]
            if git["sha1"] != revision[0] or git.get("dirty", False) is not revision[1]:
                raise SourceError("unexpected revision claim")
        # Cargo 1.88 writes this marker outside the archive. Only the exact
        # root marker is allowed, and it never counts as a packaged input.
        compare_directory(source, {**files, Path(".cargo-ok"): b'{"v":1}'})
        return set(files)
    except (OSError, KeyError, tarfile.TarError, json.JSONDecodeError):
        raise SourceError("unreadable archive, source or metadata") from None

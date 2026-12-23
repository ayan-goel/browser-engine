"""List source differences for ADR 144. Never build or extract historical inputs."""
from collections import Counter
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import stat
import tarfile

import check
from sources import SourceError, archive_files

HERE = Path(__file__).resolve().parent
BASELINES = check.ROOT / "target/audit-review"
WASMI_REVISION = "02621ad7a7f769dc97524075a693cc96e2049cb5"
WASMI_ARCHIVE = "7c082c5b52c45f904ca579b2b25170caa253de4f5f6395c0a5641d89ede3e677"
INVENTORY = "127e20841b25b7c518399639bb1e97a9e19c1bda3b4511ba0d296fa74eb6780f"
APPLE = "d6a84d27a15ae8a1e7b92f7beedc57561bb510ff0d04d174356a9ab3d52bf489"


def pinned(path, digest):
    if not stat.S_ISREG(path.lstat().st_mode):
        raise SourceError("expected a regular input")
    data = path.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise SourceError("review input digest mismatch")
    return data


def classify(old, new):
    # Compare raw bytes at identical paths. No heuristic can establish that
    # moved or edited code retains a previous reviewer's conclusions.
    result = {}
    for path in sorted(old.keys() | new.keys()):
        if path not in old:
            result[path] = "added"
        elif path not in new:
            result[path] = "removed"
        else:
            result[path] = "equal" if old[path] == new[path] else "changed"
    return result


def wasmi_source(path):
    return path == Path("build.rs") or path.parts[0] in {"build", "src"}


def historical_wasmi():
    # The report pins a repository commit. Preserve its directory structure
    # rather than assuming a published package has the same contents.
    data = pinned(BASELINES / "wasmi.tar.gz", WASMI_ARCHIVE)
    prefix = f"wasmi-{WASMI_REVISION}/crates/"
    with tarfile.open(fileobj=BytesIO(data), mode="r:gz") as archive:
        if archive.pax_headers.get("comment") != WASMI_REVISION:
            raise SourceError("unexpected Wasmi revision")
        return {Path(item.name.removeprefix(prefix)): archive.extractfile(item).read()
                for item in archive if item.isfile() and item.name.startswith(prefix)}


def comparisons(verified):
    sources = {root.name: root for root in verified}

    def package(name):
        root = sources[name]
        return {path: (root / path).read_bytes() for path in verified[root]}

    for old, current, digest in [
        ("ring-0.17.11", "ring-0.17.14",
         "da5349ae27d3887ca812fb375b45a4fbb36d8d12d2df394968cd86e35683fe73"),
        ("rustls-webpki-0.103.16", "rustls-webpki-0.103.17",
         "4443b1b6d39d7c663139942cc4558262562d2c84123bb6282ef177009ca8b281"),
    ]:
        before = archive_files(BASELINES / f"{old}.crate", old, digest)
        changes = classify(before, package(current))
        yield current, changes
        if current == "ring-0.17.14":
            # Object rows name translation units only. Keep headers and build
            # scripts in the full comparison even when every unit matches.
            rows = pinned(HERE / "apple.txt", APPLE).decode().splitlines()
            units = [Path(row.split()[1]) for row in rows if row.startswith("object ")]
            yield "ring-apple-units", {path: changes[path] for path in units}

    baseline = historical_wasmi()
    for directory in ("wasmi", "core", "collections", "ir"):
        name = "wasmi" if directory == "wasmi" else f"wasmi_{directory}"
        before = {path.relative_to(directory): data for path, data in baseline.items()
                  if path.is_relative_to(directory) and wasmi_source(path.relative_to(directory))}
        current = f"{name}-2.0.6"
        after = {path: data for path, data in package(current).items() if wasmi_source(path)}
        yield current, classify(before, after)


def main():
    pinned(HERE / "reviewed.txt", INVENTORY)
    results = list(comparisons(check.main()))
    for name, paths in results:
        totals = Counter(paths.values())
        print(name, *(f"{key}={totals[key]}" for key in ("equal", "changed", "added", "removed")))
        for path, status in paths.items():
            if status != "equal":
                print(name, status, path.as_posix())


if __name__ == "__main__":
    try:
        main()
    except (OSError, SourceError, KeyError, tarfile.TarError):
        raise SystemExit("Check the ADR 144 inputs, digests and offline cache.") from None

"""Evidence required in addition to the signed package and its exit status."""
import select


def check_artifact(role, symbols, binary, instrumented):
    # The Rust static archives in Browser and Broker can carry socket
    # imports from std alone. Check for the Swift guard's own key too.
    if role in {"Browser", "Broker", "Launcher"}:
        if (b"CompositionAccessRoot" in binary) != instrumented:
            raise ValueError(f"Unexpected access guard in {role}")
    required = {b"_socket", b"_connect", b"_bind"}
    if instrumented:
        if not required <= symbols:
            raise ValueError(f"Missing access imports in {role}")
    elif role not in {"Browser", "Broker"} and symbols & required:
        raise ValueError(f"Unexpected socket imports in {role}")


def check_bound_launcher(symbols):
    # Match the separate v4 proof. A linked alternate owner makes a
    # successful page an ambiguous test of the launch requirement.
    forbidden = {b"_posix_spawn", b"_wait4", b"_waitpid", b"_kill", b"_proc_pidinfo"}
    if symbols & forbidden or b"_getrusage" not in symbols or not any(
            b"launchRequirement" in name for name in symbols):
        raise ValueError("Missing launch constraint or unexpected process owner")


def check_receipt(code, output):
    expected = (b"Rejected a mismatched scan and a skipped broker operation\n"
                b"Two signed windows matched 2097152 RGBA bytes, final URL, title and one omitted image\n"
                b"Signed session preserved failures, rejected a stopped reply, enforced style policy and restored Back\n")
    if code != 0 or output != expected:
        raise ValueError("Incomplete signed composition")


def snapshot(root):
    # Positive opens may change atime. No probe may write or replace a file.
    result = {}
    for path in (root / "document", root / "profile", root / "profile/history"):
        stat = path.lstat()
        result[path] = (stat.st_mode, stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_ctime_ns)
    return result


def quiet(listener):
    if select.select([listener], [], [], 0)[0]:
        raise ValueError("Unexpected connection to the fixture listener")

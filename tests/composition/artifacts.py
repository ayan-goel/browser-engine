"""Local, opt-in observation of the verified arm64 composition."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess

ROLES = {
    "Browser": "MacOS/Browser",
    "Launcher": "XPCServices/Launcher.xpc/Contents/MacOS/Launcher",
    "Raster": "XPCServices/Launcher.xpc/Contents/MacOS/Raster",
    "Broker": "XPCServices/Broker.xpc/Contents/MacOS/Broker",
    "Controlled": "XPCServices/Broker.xpc/Contents/MacOS/Controlled",
}


def output(*args):
    return subprocess.check_output(args, text=True, stderr=subprocess.DEVNULL, timeout=30).strip()


def source():
    # Check the working copy as well as the index. The target checkout
    # may be a staged archive with a known tree and no attached branch.
    tree = output("git", "write-tree")
    if (not re.fullmatch("[0-9a-f]{40}", tree) or output("git", "diff", "--name-only")
            or output("git", "ls-files", "--others", "--exclude-standard")):
        raise ValueError("Expected an unchanged staged source tree")
    return tree


def direct_links(text):
    # The first line contains the temporary bundle path. Never export it
    # or echo an unknown install name. This checks direct imports only.
    result = set()
    for row in text.splitlines()[1:]:
        path, separator, _ = row.strip().partition(" (compatibility version ")
        if (not separator or not path.startswith(("/usr/lib/", "/System/Library/"))
                or not re.fullmatch(r"/[a-zA-Z0-9_./+\-]+", path)
                or any(part in ("", ".", "..") for part in path.split("/")[1:])
                or any(name in path for name in ("WebKit", "WebCore", "JavaScriptCore"))):
            raise ValueError("Unexpected direct load path")
        result.add(path)
    if not result:
        raise ValueError("Missing direct imports")
    return sorted(result)


def binaries(*, network=False):
    names = ROLES.copy()
    if network:
        # The real child has a distinct signed name. Never label a
        # controlled fixture observation as a network implementation.
        path = Path(names.pop("Controlled")).with_name("Network")
        names["Network"] = str(path)
    return names


def artifact(role, arch, data, guest, *, network=False):
    if role not in binaries(network=network) or arch != "arm64" or not data:
        raise ValueError("Unexpected role or architecture")
    # The complete module must occur once in the disposable tool. Merely
    # finding its header or its digest cannot establish byte equality.
    if not guest.startswith(b"\0asm\x01\0\0\0") or len(guest) <= 8:
        raise ValueError("Missing renderer module")
    if data.count(guest) != int(role == "Raster"):
        raise ValueError("Unexpected renderer placement")
    return {"bytes": len(data), "sha256": sha256(data).hexdigest()}


def observe(app, expected, *, network=False, root=Path(".")):
    if source() != expected:
        raise ValueError("Source tree changed during build")
    guest = (root / "target/renderer.wasm").read_bytes()
    roles = {}
    for role, relative in binaries(network=network).items():
        binary = app / "Contents" / relative
        if not binary.is_file() or binary.is_symlink():
            raise ValueError("Expected a regular executable")
        entry = artifact(role, output("lipo", "-archs", binary), binary.read_bytes(), guest, network=network)
        entry["direct"] = direct_links(output("otool", "-L", binary))
        roles[role] = entry
    return {
        "tree": expected,
        "lock_sha256": sha256((root / "Cargo.lock").read_bytes()).hexdigest(),
        "renderer": {"bytes": len(guest), "sha256": sha256(guest).hexdigest()},
        "architecture": "arm64",
        "profile": "release",
        "os": output("sw_vers", "-productVersion"),
        "sdk": output("xcrun", "--sdk", "macosx", "--show-sdk-version"),
        "rustc": output("rustc", "-V"),
        "swift": output("swiftc", "--version").splitlines()[0],
        "clang": output("clang", "--version").splitlines()[0],
        "roles": roles,
    }

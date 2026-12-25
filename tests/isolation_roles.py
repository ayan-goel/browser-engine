"""Check the Rust dependency boundaries and signing inputs without building a Mac app."""
import json
import plistlib
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "rust"))
from project_rust import use_project_rust


MAC = "aarch64-apple-darwin"
GUEST = "wasm32-unknown-unknown"


def cargo(command, *args):
    return subprocess.check_output(["cargo", command, "--locked", "--offline", *args], text=True)


def graph(package, target, features, edges):
    # Resolve each role separately. A workspace feature union would blur
    # the difference between the host ABI and the import-free guest.
    args = ["-p", package, "--target", target, "--edges", edges, "--prefix", "none",
            "--no-dedupe", "--format", "{p}\t{f}"]
    if features:
        args.extend(["--features", features])
    for line in cargo("tree", *args).splitlines():
        description, enabled = line.rsplit("\t", 1)
        yield description.split()[0], enabled


def check_graph(workspace, package, expected, *, target=MAC, features="", edges="normal", allowed=()):
    # The synthetic child is an example. Its in-memory reference peer uses
    # dev dependencies that must stay outside the service library.
    resolved = set(graph(package, target, features, edges))
    actual = {f"{name}:{flags}" if flags else name
              for name, flags in resolved if name in workspace}
    wanted = set(expected.split())
    if actual != wanted:
        raise SystemExit(f"{package} ({edges}) missing {sorted(wanted - actual)}, "
                         f"unexpected {sorted(actual - wanted)}")

    names = {name for name, _ in resolved}
    restricted = {"wasmi", "rustls", "rcgen", "rquickjs", "rquickjs-sys"}
    if names & restricted != set(allowed):
        raise SystemExit(f"{package} ({edges}) unexpected runtime or peer set {sorted(names & restricted)}")


def check_grants(path, expected):
    # Plist integers compare equal to booleans in Python. Accept only true
    # Boolean values, matching the check on the signed executables.
    values = plistlib.loads(path.read_bytes())
    if set(values) != expected or any(value is not True for value in values.values()):
        raise SystemExit(f"Unexpected sandbox grants in {path}")


def main():
    use_project_rust()
    metadata = json.loads(cargo("metadata", "--no-deps", "--format-version", "1"))
    workspace = {package["name"] for package in metadata["packages"]}
    check_graph(workspace, "browser", "browser engine inflate resources")
    check_graph(workspace, "session", "session protocol:page-abi engine inflate resources",
                features="protocol/page-abi")
    broker = "broker resources inflate transport tls"
    check_graph(workspace, "broker", broker)
    check_graph(workspace, "broker", broker, edges="normal,dev", allowed={"rcgen", "rustls"})
    check_graph(workspace, "isolator", "isolator:embedded", features="embedded", allowed={"wasmi"})
    check_graph(workspace, "render-module", "render-module protocol engine inflate", target=GUEST)

    host = Path("crates/platform-macos")
    sandbox = {"com.apple.security.app-sandbox"}
    check_grants(host / "Bundle/Browser.entitlements", sandbox)
    # One owner-approved host grant. Its service and worker reuse the plain
    # sandbox files checked here, so neither can gain the file right.
    check_grants(host / "LocalFile/Host.entitlements",
                 sandbox | {"com.apple.security.files.user-selected.read-only"})
    check_grants(host / "Renderer/Launcher/Raster.entitlements", sandbox | {"com.apple.security.inherit"})


if __name__ == "__main__":
    main()

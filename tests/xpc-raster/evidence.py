"""Check an offline pair against the build inputs, independently of XPC."""
from hashlib import sha256
import json
from pathlib import Path
import plistlib
import re
import subprocess
import sys
from uuid import UUID

tests = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(tests), str(tests / "packaged"), str(tests / "composition")]
from artifacts import artifact
from isolation_roles import cargo, check_graph
from linkage import inspect
from verify import SANDBOX, signature


def check_pair(build, app, service, digest):
    client = "local.browser-engine.xpc-raster-" + build
    if (str(UUID(build)).upper() != build or not re.fullmatch("[0-9a-f]{40}", digest)
            or app.get("CFBundleIdentifier") != client or app.get("StudyBuild") != build
            or service.get("CFBundleIdentifier") != client + ".renderer"
            or service.get("ClientBuild") != build or app.get("NestedCDHash") != digest):
        raise ValueError("Unexpected role, pairing or service pin")


def check_embedding(guest, client, service):
    # Reuse the exact byte-count check with the service as the Raster role.
    # No separate executable or dynamically selected module belongs in this build.
    artifact("Browser", "arm64", client, guest)
    artifact("Raster", "arm64", service, guest)


def observe(bundle, executable):
    info = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
    folder = bundle / "Contents/MacOS"
    binary = folder / executable
    if info["CFBundleExecutable"] != executable or list(folder.iterdir()) != [binary]:
        raise ValueError("Unexpected executable layout")
    inspect(binary)
    digest = signature(bundle, info["CFBundleIdentifier"], {SANDBOX})
    display = subprocess.run(["codesign", "-dvvv", bundle], check=True,
                             text=True, capture_output=True)
    if "Signature=adhoc" not in display.stderr.splitlines():
        raise ValueError("Expected ad hoc signing")
    return info, digest, binary.read_bytes()


def verify(bundle, rule):
    subprocess.run(["codesign", "--verify", "--strict", "-R=" + rule, bundle], check=True)


def audit(app, build):
    workspace = json.loads(cargo("metadata", "--no-deps", "--format-version", "1"))
    check_graph({p["name"] for p in workspace["packages"]}, "isolator",
                "isolator:embedded,host-probe", features="host-probe", allowed={"wasmi"})
    services = app / "Contents/XPCServices"
    renderer = services / "Renderer.xpc"
    if list(services.iterdir()) != [renderer]:
        raise ValueError("Unexpected service layout")
    host, outer, client = observe(app, "Study")
    service, inner, binary = observe(renderer, "Renderer")
    check_pair(build, host, service, inner)
    if service["CFBundlePackageType"] != "XPC!" or service["XPCService"] != {
            "ServiceType": "Application", "RunLoopType": "NSRunLoop"}:
        raise ValueError("Unexpected service configuration")
    verify(app, f'identifier "{host["CFBundleIdentifier"]}" and info[StudyBuild] = "{build}"')
    verify(renderer, f'identifier "{service["CFBundleIdentifier"]}" and cdhash H"{inner}"')
    guest = Path("target/renderer.wasm").read_bytes()
    check_embedding(guest, client, binary)
    print(f"build={build} client={outer} service={inner} guest={sha256(guest).hexdigest()}")


if __name__ == "__main__":
    audit(Path(sys.argv[1]), sys.argv[2])

"""Seal only the three test roles in the private bundle."""
from pathlib import Path
import plistlib
import subprocess
import sys
import uuid

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaged"))
from verify import SANDBOX, sign, signature


def update(bundle, **fields):
    path = bundle / "Contents/Info.plist"
    info = plistlib.loads(path.read_bytes())
    path.write_bytes(plistlib.dumps(dict(info, **fields)))


app = Path(sys.argv[1])
identifier = sys.argv[2]
service = app / "Contents/XPCServices/Broker.xpc"
tool = service / "Contents/MacOS/Controlled"
role = identifier + ".broker"
build = str(uuid.uuid4()).upper()
subprocess.run(["codesign", "--force", "--sign", "-", "--options", "runtime",
                "-i", role + ".child", "--entitlements",
                "crates/platform-macos/Renderer/Launcher/Raster.entitlements", tool], check=True)
pin = signature(tool, role + ".child", {SANDBOX, "com.apple.security.inherit"})
update(service, CFBundleIdentifier=role, NestedCDHash=pin, ClientBuild=build)
update(app, CFBundleIdentifier=identifier, BrokerCDHash=sign(service, role), StudyBuild=build)
sign(app, identifier)

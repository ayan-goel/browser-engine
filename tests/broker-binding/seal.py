"""Pin a fresh host, XPC service and controlled example for one observation."""
from pathlib import Path
import plistlib
import subprocess
import sys
import uuid

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaged"))
from verify import IDENTIFIER, SANDBOX, check, sign, signature


def update(bundle, **fields):
    path = bundle / "Contents/Info.plist"
    info = plistlib.loads(path.read_bytes())
    path.write_bytes(plistlib.dumps(dict(info, **fields)))


app = Path(sys.argv[1])
mode = sys.argv[2]
check(mode in ("normal", "resistant"), "Unexpected fixture build")
service = app / "Contents/XPCServices/Broker.xpc"
tool = service / "Contents/MacOS/Controlled"
role = IDENTIFIER + ".broker"
build = str(uuid.uuid4()).upper()

subprocess.run(["codesign", "--force", "--sign", "-", "--options", "runtime",
                "-i", role + ".child", "--entitlements",
                "crates/platform-macos/Renderer/Launcher/Raster.entitlements", tool], check=True)
pin = signature(tool, role + ".child", {SANDBOX, "com.apple.security.inherit"})
update(service, NestedCDHash=pin, WrongHash="0" * 40, ClientBuild=build, BindingMode=mode)
update(app, BrokerCDHash=sign(service, role), StudyBuild=build, LSMinimumSystemVersion="14.4")
sign(app, IDENTIFIER)

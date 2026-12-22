"""Check the complete signed offline process tree before running the session."""
from pathlib import Path
import plistlib
import subprocess
import sys

app = Path(sys.argv[1])
identifier = sys.argv[2]
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaged"))
from verify import SANDBOX, check, signature


def info(path):
    return plistlib.loads((path / "Contents/Info.plist").read_bytes())


signature(app, identifier, {SANDBOX})
for name, pin, tool, suffix in [
    ("Launcher", "NestedCDHash", "Raster", ".raster"),
    ("Broker", "BrokerCDHash", "Controlled", ".child"),
]:
    service = app / "Contents/XPCServices" / (name + ".xpc")
    child = service / "Contents/MacOS" / tool
    role = identifier + "." + name.lower()
    check(signature(service, role, {SANDBOX}) == info(app)[pin], "Incorrect service seal")
    expected = {SANDBOX, "com.apple.security.inherit"}
    check(signature(child, role + suffix, expected) == info(service)["NestedCDHash"], "Wrong tool seal")
    check(info(service)["ClientBuild"] == info(app)["StudyBuild"], "Wrong caller build")

subprocess.run([app / "Contents/MacOS/Browser"], check=True, timeout=90,
               env={}, stdin=subprocess.DEVNULL, cwd="/")

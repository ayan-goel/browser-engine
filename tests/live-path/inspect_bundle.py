"""Check the signed roles of the trial app: grants, pins, script and socket code."""
from pathlib import Path
import plistlib
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "inline-script"))
import inline_payload  # noqa: E402

SANDBOX = "com.apple.security.app-sandbox"
INHERIT = "com.apple.security.inherit"
CLIENT = "com.apple.security.network.client"
# The real child prints this on a refused launch, so it survives stripping.
MARK = b"browser-engine network child"
# Two parts of the page model that only the script worker embeds.
PAGE_SCRIPTS = b"const view = { width: host.width, height: host.height };", b"const modular = (el) =>"


def roles(app, identifier, child, trial, scripts=False):
    """Only the broker of a signed online package may hold the grant."""
    broker = app / "Contents/XPCServices/Broker.xpc"
    launcher = app / "Contents/XPCServices/Launcher.xpc"
    tool = "Network" if child == "sockets" else "Controlled"
    table = {
        "app": (app, app / "Contents/MacOS/Browser", identifier, {SANDBOX}),
        "broker": (broker, broker / "Contents/MacOS/Broker", identifier + ".broker",
                   {SANDBOX, CLIENT} if trial else {SANDBOX}),
        "child": (None, broker / "Contents/MacOS" / tool, identifier + ".broker.child", {SANDBOX, INHERIT}),
        "launcher": (launcher, launcher / "Contents/MacOS/Launcher", identifier + ".launcher", {SANDBOX}),
        "raster": (None, launcher / "Contents/MacOS/Raster", identifier + ".launcher.raster", {SANDBOX, INHERIT}),
    }
    if scripts:
        # The one program with a script engine. It holds what Raster holds.
        table["script"] = (None, launcher / "Contents/MacOS/Script", identifier + ".launcher.script",
                           {SANDBOX, INHERIT})
    return table


def approval_digest(fields):
    """Return only the full SHA-256 corresponding to the active signing pin."""
    def single(prefix):
        values = [field[len(prefix):] for field in fields if field.startswith(prefix)]
        if len(values) != 1:
            raise SystemExit("missing or ambiguous app signing identity")
        return values[0]

    # CDHash is a truncated identifier even when the signature uses SHA-256.
    # Never substitute that shorter string for the digest the owner approves.
    if single("Hash type=") != "sha256 size=32":
        raise SystemExit("unexpected app signing hash type")
    full = single("CandidateCDHashFull sha256=")
    if not re.fullmatch("[0-9a-f]{64}", full) or single("CDHash=") != full[:40]:
        raise SystemExit("invalid or inconsistent app signing digest")
    return full


def judge(role, actual, fields, name, grants):
    # INVARIANT: compare the whole set. An extra grant must fail even when
    # every sampled denial still passes.
    if set(actual) != grants or any(value is not True for value in actual.values()):
        raise SystemExit(f"{role} grants {sorted(actual)}")
    if f"Identifier={name}" not in fields:
        raise SystemExit(f"{role} identifier")
    if not any("flags=" in field and "runtime" in field for field in fields):
        raise SystemExit(f"{role} hardening")
    [value] = [field[7:] for field in fields if field.startswith("CDHash=")]
    return value


def pins(infos, hashes):
    expected = {("app", "NestedCDHash"): "launcher", ("app", "BrokerCDHash"): "broker",
                ("launcher", "NestedCDHash"): "raster", ("broker", "NestedCDHash"): "child"}
    if "script" in hashes:
        expected["launcher", "ScriptCDHash"] = "script"
    elif "ScriptCDHash" in infos["launcher"]:
        raise SystemExit("launcher pins a script worker that is not here")
    for (holder, key), role in expected.items():
        if infos[holder].get(key) != hashes[role]:
            raise SystemExit(f"{holder} does not pin {role}")
    build = infos["app"].get("StudyBuild")
    if not build or any(infos[role].get("ClientBuild") != build for role in ("broker", "launcher")):
        raise SystemExit("a service belongs to another build")


def check_code(role, child, data):
    # INVARIANT: page scripts run in one program that has no socket code.
    # Judge by content, independently of the executable filename.
    if any(marker in data for marker in inline_payload.MARKERS):
        raise SystemExit(f"{role} contains script bindings")
    found = [marker in data for marker in PAGE_SCRIPTS]
    if any(found) if role != "script" else not all(found):
        raise SystemExit(f"{role} page script bindings")
    if (MARK in data) is not (role == "child" and child == "sockets"):
        raise SystemExit(f"{role} socket code")


# Only the signed HTTPS worker may evaluate a website. Require the
# entire API subset, including both the fetch switch and its readback.
TRUST = {
    "_SecTrustCreateWithCertificates", "_SecTrustEvaluateWithError",
    "_SecTrustGetTrustResult", "_SecTrustCopyResult", "_SecTrustCopyCertificateChain",
    "_SecTrustSetNetworkFetchAllowed", "_SecTrustGetNetworkFetchAllowed",
    "_SecPolicyCreateSSL", "_SecPolicyCreateRevocation", "_kSecTrustCertificateTransparency",
}


def check_trust(role, identifier, imports):
    worker = role == "child" and identifier == "local.browser-engine.https"
    used = {s for s in imports if s.startswith(("_SecTrust", "_SecPolicyCreateRevocation",
                                                 "_SecPolicyCreateSSL", "_kSecTrust"))}
    if not imports or used != (TRUST if worker else set()):
        raise SystemExit(f"{role} unexpected trust imports")


def inspect(app, identifier, child, trial, scripts=False):
    table = roles(app, identifier, child, trial, scripts)
    programs = {path for path in app.rglob("MacOS/*")}
    if programs != {binary for _, binary, _, _ in table.values()}:
        raise SystemExit("unexpected programs in the bundle")
    hashes, infos = {}, {}
    for role, (bundle, binary, name, grants) in table.items():
        shown = subprocess.run(["codesign", "-dvvvv", "--entitlements", "-", "--xml", binary],
                               check=True, capture_output=True)
        fields = shown.stderr.decode().splitlines()
        if role == "app":
            digest = approval_digest(fields)
        hashes[role] = judge(role, plistlib.loads(shown.stdout), fields, name, grants)
        if bundle:
            infos[role] = plistlib.loads((bundle / "Contents/Info.plist").read_bytes())
        # Socket code belongs to one program of one variant and nowhere else.
        check_code(role, child, binary.read_bytes())
        imports = subprocess.check_output(["nm", "-ju", binary], text=True).splitlines()
        check_trust(role, identifier, imports)
        linked = subprocess.run(["otool", "-L", binary], check=True, capture_output=True, text=True).stdout
        for line in linked.splitlines()[1:]:
            if not line.strip().startswith(("/usr/lib/", "/System/Library/")) or "WebKit" in line:
                raise SystemExit(f"{role} unexpected direct library")
    pins(infos, hashes)
    return digest


def online(identifier, child, options):
    if options == ["--scripts"]:
        # Compiled replies only. This package can reach no site.
        if child != "replies" or identifier == "local.browser-engine.https":
            raise SystemExit(2)
        return False
    if options not in ([], ["--trial"], ["--browser"]) or (options and child != "sockets"):
        raise SystemExit(2)
    if (options == ["--browser"]) != (identifier == "local.browser-engine.https"):
        raise SystemExit(2)
    return bool(options)


def main():
    app, identifier, child = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    options = sys.argv[4:]
    scripts = options in (["--browser"], ["--scripts"])
    digest = inspect(app, identifier, child, online(identifier, child, options), scripts)
    count = "six roles, exact grants, five" if scripts else "five roles, exact grants, four"
    print(f"Checked {count} pins and socket code ({child}). "
          f"App CodeDirectory SHA-256 {digest}")


if __name__ == "__main__":
    main()

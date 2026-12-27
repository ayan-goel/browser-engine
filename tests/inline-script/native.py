"""Signed Mac checks. The only HTML inputs are literals in this test."""
from itertools import count
from pathlib import Path
import plistlib
import re
import subprocess
import sys

from channel import Binding, CheckError, exchange
from inline_payload import require_worker
from streams import refusals


def worker_hash(fields):
    pins = [field[7:] for field in fields if field.startswith("CDHash=")]
    # Reserve zero for the negative control. Ambiguous output cannot
    # identify the executable whose grants the driver inspected.
    if len(pins) != 1 or not re.fullmatch("[0-9a-f]{40}", pins[0]) or pins[0] == "0" * 40:
        raise CheckError("worker code hash")
    return pins[0]


def verify(app):
    binary = app / "Contents/MacOS/script-worker"
    subprocess.run(["codesign", "--verify", "--strict", "--deep", app], check=True)
    signature = subprocess.run(
        ["codesign", "-dvvv", "--entitlements", "-", "--xml", binary],
        check=True, capture_output=True,
    )
    fields = signature.stderr.decode().splitlines()
    grants = plistlib.loads(signature.stdout)
    # INVARIANT: verify the full set on this signed executable. Observed
    # denials could miss an unrelated new permission.
    if (set(grants) != {"com.apple.security.app-sandbox"}
            or grants["com.apple.security.app-sandbox"] is not True
            or "Identifier=local.browser-engine.script-worker" not in fields
            or not any("flags=" in line and "runtime" in line for line in fields)):
        raise CheckError("worker signing or grants")
    libraries = subprocess.check_output(["otool", "-L", binary], text=True)
    for line in libraries.splitlines()[1:]:
        if (not line.strip().startswith(("/usr/lib/", "/System/Library/"))
                or any(name in line for name in ("WebKit", "JavaScriptCore", "WebCore"))):
            raise CheckError("worker linkage")
    require_worker(binary.read_bytes())
    return binary, worker_hash(fields)


def build_verifier(root, pin):
    bundle = root / "IdentityCheck.app"
    executable = bundle / "Contents/MacOS/IdentityCheck"
    executable.parent.mkdir(parents=True)
    info = dict(CFBundleIdentifier="local.browser-engine.inline-verifier",
                CFBundleExecutable=executable.name, CFBundlePackageType="APPL",
                NestedCDHash=pin, RejectedCDHash="0" * 40)
    (bundle / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
    # Reuse the existing offline Security framework check. No page data,
    # worker paths or caller-supplied requirement strings go to this tool.
    subprocess.run(["swiftc", "-O", "-warnings-as-errors", "-module-cache-path",
                    root / "module-cache", "crates/platform-macos/Renderer/Identity.swift",
                    "tests/inline-script/main.swift", "-o", executable], check=True)
    subprocess.run(["codesign", "--force", "--timestamp=none", "--sign", "-",
                    "--options", "runtime", bundle], check=True)
    subprocess.run(["codesign", "--verify", "--strict", bundle], check=True)
    return executable


def main(app):
    if sys.platform != "darwin":
        raise CheckError("Mac required")
    binary, pin = verify(app)
    verifier = build_verifier(app.parent, pin)
    refusals(binary)
    runs = count(1)

    def run(html, **options):
        return exchange(binary, verifier, next(runs), html, **options)

    source = ("<style>.on{background:red}</style><body><script>"
              "const x=document.body;"
              "Promise.resolve().then(()=>x.className='on')</script>"
              "<script>if(x.className!=='on')throw Error();"
              "document.addEventListener('DOMContentLoaded',()=>setTimeout(()=>x.setAttribute('style','background:blue'),0));globalThis.old=1</script>")
    for mask, color in enumerate((b"\0\0\xff\xff", b"\0\0\xff\xff", b"\xff\0\0\xff", b"\xff"*4)):
        pixels = run(source, blocks=mask)
        if pixels != color * (Binding.size // 4):
            raise CheckError("style mask or task order")
    fresh = ("<body style='background:green'><script>"
             "for(const k of ['old','fetch','eval','Function','process','require','localStorage'])"
             "if(k in globalThis)throw Error()</script>")
    run(fresh, requirement="wrong-hash")
    run(fresh, requirement="wrong-role")
    print("Withheld both openings after live role and hash mismatches")
    run(fresh, disconnect=True)
    print("Worker exited on reply reader loss with request still open")
    run(fresh, cancel=True)
    run(fresh, change=lambda message: message[:-1], status=18)
    run(fresh, change=lambda message: message + b"x", status=18)
    run(fresh, change=lambda message: message[:12] + bytes(8) + message[20:], status=18)
    run("<script>1</script><meta http-equiv=refresh>", status=18)
    run("<script>throw Error('private')</script>", status=3)
    run("<script>while(true){}</script>", status=10)
    if run(fresh) != b"\0\x80\0\xff" * (Binding.size // 4):
        raise CheckError("fresh document")
    if verify(app) != (binary, pin):
        raise CheckError("worker identity changed")
    print("Signed inline worker passed four masks, cancellation, six refusals and fresh paint")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())

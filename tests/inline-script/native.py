"""Signed Mac checks. The only HTML inputs are literals in this test."""
from itertools import count
from pathlib import Path
import plistlib
import subprocess
import sys

from channel import Binding, CheckError, exchange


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
    return binary


def main(app):
    if sys.platform != "darwin":
        raise CheckError("Mac required")
    binary = verify(app)
    runs = count(1)

    def run(html, **options):
        return exchange(binary, next(runs), html, **options)

    source = ("<style>.on{background:red}</style><body id=x><script>"
              "const x=document.getElementById('x');"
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
    run(fresh, cancel=True)
    run(fresh, change=lambda message: message[:-1], status=18)
    run(fresh, change=lambda message: message + b"x", status=18)
    run(fresh, change=lambda message: message[:12] + bytes(8) + message[20:], status=18)
    run("<script>1</script><meta http-equiv=refresh>", status=18)
    run("<script>throw Error('private')</script>", status=3)
    run("<script>while(true){}</script>", status=10)
    if run(fresh) != b"\0\x80\0\xff" * (Binding.size // 4):
        raise CheckError("fresh document")
    verify(app)
    print("Signed inline worker passed four masks, cancellation, six refusals and fresh paint")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())

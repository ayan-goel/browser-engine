"""Build the local decoder only from verified copies. Never modify the installed libraries."""
from hashlib import sha256
from pathlib import Path
from subprocess import check_output, run
import plistlib
import sys
import uuid

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PREFIX = Path("/opt/homebrew/opt")
SYSTEM = {"/usr/lib/libSystem.B.dylib", "/usr/lib/libc++.1.dylib"}


def imports(file):
    lines = check_output(["otool", "-L", file], text=True).splitlines()[1:]
    return [line.strip().split(" (compatibility")[0] for line in lines]


def build(work, opt):
    app = work / "Images.app/Contents"
    executable = app / "MacOS/Decode"
    libs = app / "Frameworks"
    libs.mkdir(parents=True)
    executable.parent.mkdir()
    local = work / "sources"
    names = {}
    for line in (HERE / "inputs.txt").read_text().splitlines():
        digest, relative = line.split()
        data = (PREFIX / relative).read_bytes()
        if sha256(data).hexdigest() != digest:
            raise ValueError(f"review new input before building: {relative}")
        file = local / relative
        if file.suffix == ".dylib":
            file = libs / file.name
            names[str(PREFIX / relative)] = file
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)

    # Homebrew's AVIF build also links the encoder and its metrics dependency.
    # Require the four recorded libraries and resolve them inside the bundle.
    for file in names.values():
        args = ["install_name_tool", "-id", "@executable_path/../Frameworks/" + file.name]
        for dep in imports(file)[1:]:
            if dep not in SYSTEM:
                args.extend(["-change", dep, "@loader_path/" + names[dep].name])
        run([*args, file], check=True)
        run(["codesign", "--force", "--sign", "-", "--timestamp=none", file], check=True)
        for dep in imports(file)[1:]:
            if dep not in SYSTEM and dep not in {"@loader_path/" + p.name for p in names.values()}:
                raise ValueError("unexpected external image dependency")
    run(["clang", "-std=c11", "-Wall", "-Wextra", "-Werror", opt,
         "-I", local / "webp/include", "-I", local / "libavif/include",
         HERE / "decode.c", local / "webp/lib/libwebpdecoder.a",
         libs / "libavif.16.dylib", "-o", executable], check=True)
    if set(imports(executable)) != {"/usr/lib/libSystem.B.dylib", "@executable_path/../Frameworks/libavif.16.dylib"}:
        raise ValueError("unexpected decoder dependency")
    (app / "Info.plist").write_bytes(plistlib.dumps({
        "CFBundleIdentifier": "local.browser-engine.images." + str(uuid.uuid5(uuid.NAMESPACE_DNS, "images.browser-engine.local")),
        "CFBundleExecutable": "Decode", "CFBundlePackageType": "APPL"}))
    run(["codesign", "--force", "--sign", "-", "--timestamp=none", "--entitlements",
         ROOT / "crates/protocol/macos/Worker.entitlements", app.parent], check=True)
    run(["codesign", "--verify", "--deep", "--strict", app.parent], check=True)
    grants = check_output(["codesign", "-d", "--entitlements", "-", "--xml", executable])
    if plistlib.loads(grants) != {"com.apple.security.app-sandbox": True}:
        raise ValueError("wrong worker capabilities")
    return executable


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve(), sys.argv[2])

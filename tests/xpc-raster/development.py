"""Constrain the responsible app in the explicitly selected local XPC study."""
from pathlib import Path
import plistlib
import sys
from uuid import UUID

from evidence import audit, check_signer

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "service-seal"))
from team import SANDBOX, _seal
from pins import change


def seal_pair(app, build, selection):
    if str(UUID(build)).upper() != build:
        raise ValueError("Invalid build identity")
    client = "local.browser-engine.xpc-raster-" + build
    renderer = app / "Contents/XPCServices/Renderer.xpc"
    info = renderer / "Contents/Info.plist"
    config = plistlib.loads(info.read_bytes())
    check_signer(config, None)
    leaf, team = selection
    config.update(DevelopmentLeaf=leaf, DevelopmentTeam=team)
    check_signer(config, selection)
    info.write_bytes(plistlib.dumps(config))

    # The responsible constraint and the caller requirement cover different
    # relationships. Seal both before pinning the final service in its app.
    rule = app.parent / "responsible.plist"
    inner = _seal(renderer, client + ".renderer", SANDBOX, leaf, team, ("Responsible", client, rule))
    change(app, "NestedCDHash", inner)
    _seal(app, client, SANDBOX, leaf, team)
    audit(app, build, selection)


if __name__ == "__main__":
    seal_pair(Path(sys.argv[1]), sys.argv[2], tuple(sys.stdin.read().splitlines()))

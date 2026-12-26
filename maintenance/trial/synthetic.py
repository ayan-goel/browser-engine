"""Test inputs only. The command has no review loader or publisher override."""

import json

from ct_freshness import revision
from publishers import batch, digest
from review import PINS, Policy


def ct_list(version=525, asset=33, **extra):
    return json.dumps({"version": str(version), "assetVersion": asset, **extra}).encode()


def inputs(version=525, asset=33, **extra):
    return {**dict.fromkeys(batch("e2m04"), b"{}"), "apple": ct_list(version, asset, **extra)}


def policy(files):
    pins = {key: digest(data) for key, data in files.items() if key in PINS}
    return Policy(pins, revision(files["apple"]), "fixture receipt", "fixture Apple", "fixture Amazon")

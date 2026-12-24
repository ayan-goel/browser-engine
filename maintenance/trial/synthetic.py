"""Test inputs only. The command has no review loader or publisher override."""

import json

from ct_freshness import revision
from publishers import TARGETS, digest
from review import Policy


def ct_list(version=525, asset=33, **extra):
    return json.dumps({"version": str(version), "assetVersion": asset, **extra}).encode()


def inputs(version=525, asset=33, **extra):
    return {**dict.fromkeys(TARGETS, b"{}"), "apple": ct_list(version, asset, **extra)}


def policy(files):
    pins = {key: digest(data) for key, data in files.items() if key not in ("rootca3", "e2m03")}
    return Policy(pins, revision(files["apple"]), "fixture receipt", "fixture Apple", "fixture Amazon")

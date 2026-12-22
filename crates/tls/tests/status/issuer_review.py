"""Replay ADR 126 on local DER files only, outside the browser and its trust store."""

from hashlib import sha256
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile


# The labels are local filenames. Only the full digest identifies each issuer.
ISSUERS = {
    "8FE4FB0A": "8fe4fb0af93a4d0d67db0bebb23e37c71bf325dcbcdd240ea04daf58b47e1840",
    "18F1FC7F": "18f1fc7f205df8adddeb7fe007dd57e3af375a9c4d8d73546bf4f1fed1e18d35",
    "16AF57A9": "16af57a9f676b0ab126095aa5ebadef22ab31119d644ac95cd4b93dbf3f26aeb",
    "174E1DE7": "174e1de77c8d93c68ecd2bd2ea6e191b584db850277a834aac898b7c80a91c70",
    "B6F6559B": "b6f6559bbce0a2cc91e507b5d7319e32487edae28a063bc73b6405e6c44665b6",
}
# Each archive ID maps to a one-based line in the original CCADB gap list.
RECOVERED = {
    "271418958": 2,
    "507425109": 3,
    "159384842": 4,
    "91478106": 8,
    "87718153": 9,
    "91478107": 12,
    "5674244": 14,
    "73136199": 15,
}
HISTORICAL = "1546300800"
REVIEW = "1798000000"
GAP_LIST = "e93c67b03aa9910ef8d00f75ecba7a9c2dec74880f772426e3735bb85642dc30"
BAYERISCHE_KEY = "9d36f523c9054b46b475eecbd9b32e600c1670b81cab11f55b21b26c5e79442d"


def pinned_inputs(source, scratch):
    gaps = Path(__file__).with_name("missing.sha256").read_bytes()
    if sha256(gaps).hexdigest() != GAP_LIST:
        raise ValueError("Review the changed gap list")
    lines = gaps.decode("ascii").splitlines()
    expected = {name: lines[line - 1] for name, line in RECOVERED.items()}
    # Verify before parsing. OpenSSL sees only the exact checked bytes, even
    # if an input path changes or another certificate shares the same key.
    for name, pin in (expected | ISSUERS).items():
        # One byte past the largest reviewed file detects trailing data
        # without buffering an arbitrary archive response.
        with (source / (name + ".der")).open("rb") as candidate:
            der = candidate.read(22_349 + 1)
        if sha256(der).hexdigest() != pin:
            raise ValueError(f"Wrong certificate for {name}")
        (scratch / name).write_text(ssl.DER_cert_to_PEM_cert(der), encoding="ascii")


def verify(scratch, target, root, instant, parent=None, error=None):
    # -trusted disables default stores. Never mix the two same-key parents.
    args = ["openssl", "verify", "-attime", instant, "-trusted", root]
    if parent:
        args.extend(["-untrusted", parent])
    result = subprocess.run([*args, target], cwd=scratch, capture_output=True, text=True)
    if error is None:
        result.check_returncode()
    elif result.returncode != 2 or f"error {error} depth lookup:" not in result.stderr:
        raise ValueError(f"Unexpected verification result for {target}: {result.stderr}")


def bayerische(scratch):
    target = "159384842"
    key = subprocess.check_output(
        ["openssl", "x509", "-in", target, "-pubkey", "-noout"], cwd=scratch
    )
    spki = subprocess.check_output(
        ["openssl", "pkey", "-pubin", "-outform", "DER"], input=key
    )
    if sha256(spki).hexdigest() != BAYERISCHE_KEY:
        raise ValueError("Unexpected Bayerische key")

    # The replacement issuer did not yet exist in 2019. At the later
    # instant both paths verify without status checks. Neither grants trust.
    root = "8FE4FB0A"
    verify(scratch, target, root, HISTORICAL, "174E1DE7")
    verify(scratch, target, root, HISTORICAL, "B6F6559B", error="9 at 1")
    verify(scratch, target, root, REVIEW, error="20 at 0")
    for parent in ("174E1DE7", "B6F6559B"):
        verify(scratch, target, root, REVIEW, parent)


def replay(source):
    with tempfile.TemporaryDirectory() as directory:
        scratch = Path(directory)
        pinned_inputs(source, scratch)
        bayerische(scratch)
        # Check expiration at depth zero even if the root has also expired.
        groups = {
            "8FE4FB0A": ("271418958", "507425109"),
            "18F1FC7F": ("5674244", "73136199", "87718153"),
            "16AF57A9": ("91478106", "91478107"),
        }
        for root, targets in groups.items():
            for target in targets:
                verify(scratch, target, root, HISTORICAL)
                verify(scratch, target, root, REVIEW, error="10 at 0")
    print("Matched 8 of 15 DER gaps and 5 issuer inputs. No revocation checks.")


if __name__ == "__main__":
    replay(Path(sys.argv[1]))

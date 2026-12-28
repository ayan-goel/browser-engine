"""Generate signed CRLs only in disposable test cases."""
import hashlib
from pathlib import Path
import subprocess
import tempfile
import time
from unittest.mock import patch

import issuers


def reasoned(reasons, extensions="", *, point="fullname=URI:http://a.test/l.crl", role="e2m01"):
    # A fresh authority signs a list whose entries state why, as Amazon's do.
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        rows = [f"R\t301231000000Z\t251201000000Z{reason and ',' + reason}\t{index + 16:X}\tunknown\t/CN=leaf{index}"
                for index, reason in enumerate(reasons)]
        (folder / "index").write_text("".join(row + "\n" for row in rows))
        (folder / "number").write_text("07\n")
        (folder / "config").write_text(
            "[ca]\ndefault_ca=own\n[own]\ndatabase=index\ncrlnumber=number\ndefault_md=sha256\ncrl_extensions=ext\n"
            f"[ext]\nauthorityKeyIdentifier=keyid\n{extensions}\n[idp]\n{point}\n"
            "[req]\ndistinguished_name=name\n[name]\n")
        tool = lambda *args: subprocess.run([issuers._TOOL[0], *args], cwd=folder, check=True, capture_output=True,
                                            env={"OPENSSL_CONF": str(folder / "config"), "LC_ALL": "C"})
        tool("ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", "key")
        tool("req", "-x509", "-new", "-key", "key", "-sha256", "-days", "3", "-subj", "/CN=list", "-out", "ca",
             "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign,cRLSign")
        tool("ca", "-gencrl", "-config", "config", "-cert", "ca", "-keyfile", "key", "-crldays", "2", "-out", "list")
        tool("crl", "-in", "list", "-outform", "DER", "-out", "list.der")
        tool("x509", "-in", "ca", "-outform", "DER", "-out", "ca.der")
        pin = (folder / "ca.der", hashlib.sha256((folder / "ca.der").read_bytes()).hexdigest())
        with patch.object(issuers, "_PINS", {role: pin}):
            return issuers.check_crl(role, (folder / "list.der").read_bytes(), int(time.time()) + 1)

"""Keep offline certificate experiments outside the signed browser roles."""
from pathlib import Path
import sys

from artifacts import direct_links, output


REQUIRED = {
    "browser": set(),
    "crypto": {b"_OPENSSL_init_crypto", b"_SCT_validate", b"_X509_CRL_verify"},
    "apple": {b"_SecTrustEvaluateWithError", b"_SecPolicyCreateRevocation"},
}


def classify(libraries, symbols):
    # Static linkage leaves no dylib load command. Include defined names
    # as well as imports, and distinguish code signing from trust evaluation.
    kinds = set()
    if any(Path(path).name.startswith(("libcrypto.", "libssl.")) for path in libraries):
        kinds.add("crypto")
    for symbol in symbols.splitlines():
        if symbol.startswith((b"_OPENSSL_", b"_OpenSSL_", b"_X509_", b"_SCT_", b"_CTLOG_",
                              b"_CT_POLICY_", b"_EVP_", b"_SSL_", b"_OSSL_", b"_BIO_")):
            kinds.add("crypto")
        if symbol.startswith((b"_SecTrust", b"_SecPolicyCreateRevocation")):
            kinds.add("apple")
    return kinds


def require(libraries, symbols, role):
    # An empty symbol table or partial reference build would let a broken
    # inspection pass just because it could not see the verifier.
    if role not in REQUIRED or not libraries or not symbols.split():
        raise ValueError("Missing linkage evidence")
    expected = set() if role == "browser" else {role}
    if classify(libraries, symbols) != expected or not REQUIRED[role] <= set(symbols.splitlines()):
        raise ValueError("Unexpected certificate verifier linkage")


def inspect(binary, role="browser"):
    if binary.is_symlink() or not binary.is_file() or output("lipo", "-archs", binary) != "arm64":
        raise ValueError("Expected a regular arm64 executable")
    libraries = direct_links(output("otool", "-L", binary))
    # Raw symbol lists and checkout paths stay on the test machine.
    require(libraries, output("nm", "-j", binary).encode(), role)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.platform != "darwin":
        raise SystemExit("Expected an Apple Silicon role and executable")
    inspect(Path(sys.argv[2]), sys.argv[1])
    print(f"Verified {sys.argv[1]} certificate linkage")

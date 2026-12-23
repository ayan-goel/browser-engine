"""Local controls for the test-only certificate API boundary."""
import unittest

from linkage import classify, require


class Linkage(unittest.TestCase):
    def test_code_signing_is_distinct_from_certificate_evaluation(self):
        signing = b"_SecCodeCheckValidity\n_SecStaticCodeCreateWithPath\n_main"
        self.assertEqual(classify(["/usr/lib/libSystem.B.dylib"], signing), set())
        with self.assertRaises(ValueError):
            require([], signing, "browser")
        with self.assertRaises(ValueError):
            require(["/usr/lib/libSystem.B.dylib"], b"", "browser")

    def test_static_symbols_or_direct_crypto_library_are_refused(self):
        for name in ("libcrypto.3.dylib", "libssl.dylib", "libcrypto.dylib"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                require(["/usr/lib/" + name], b"_main", "browser")
        for symbol in (b"_X509_CRL_verify", b"_SCT_validate", b"_OPENSSL_init_crypto",
                       b"_SecTrustEvaluateWithError", b"_SecPolicyCreateRevocation"):
            with self.subTest(symbol=symbol), self.assertRaises(ValueError):
                require(["/usr/lib/libSystem.B.dylib"], symbol, "browser")

    def test_each_reference_must_show_its_own_symbols(self):
        libraries = ["/usr/lib/libSystem.B.dylib"]
        crypto = b"_SCT_validate\n_X509_CRL_verify\n_OPENSSL_init_crypto"
        apple = b"_SecTrustEvaluateWithError\n_SecPolicyCreateRevocation"
        for role, positive, other in [("crypto", crypto, apple), ("apple", apple, crypto)]:
            require(libraries, positive, role)
            for symbols in (other, positive + b"\n" + other, b"_main",
                            *[positive.replace(name, b"_missing") for name in positive.splitlines()]):
                with self.subTest(role=role, symbols=symbols), self.assertRaises(ValueError):
                    require(libraries, symbols, role)
        with self.assertRaises(ValueError):
            require(libraries, crypto, "unknown")


if __name__ == "__main__":
    unittest.main()

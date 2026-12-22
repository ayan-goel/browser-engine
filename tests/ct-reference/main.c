#include "checks.h"

#define CHAINS "crates/tls/tests/chains/"
#define HOST "valid.rootca3.demo.amazontrust.com"

// Match webpki's historical server test. No system clock or broker clock changes.
static const time_t at = 1740304936;

static X509 *fixture(const char *path)
{
    BIO *file = BIO_new_file(path, "rb");
    REQUIRE(file != NULL);
    X509 *cert = d2i_X509_bio(file, NULL);
    unsigned char trailing;
    REQUIRE(cert != NULL && BIO_read(file, &trailing, 1) == 0 && BIO_eof(file));
    BIO_free(file);
    return cert;
}

static void check_path(X509 *leaf, X509 *issuer, X509 *root, const char *host,
                       time_t when, int expected)
{
    // INVARIANT: Start empty even for the missing-root case. Never load defaults.
    X509_STORE *store = X509_STORE_new();
    STACK_OF(X509) *untrusted = sk_X509_new_null();
    X509_STORE_CTX *ctx = X509_STORE_CTX_new();
    REQUIRE(store && untrusted && ctx);
    if (root)
        REQUIRE(X509_STORE_add_cert(store, root) == 1);
    if (issuer)
        REQUIRE(sk_X509_push(untrusted, issuer) == 1);
    REQUIRE(X509_STORE_CTX_init(ctx, store, leaf, untrusted) == 1);
    REQUIRE(X509_STORE_CTX_set_purpose(ctx, X509_PURPOSE_SSL_SERVER) == 1);
    X509_STORE_CTX_set_time(ctx, 0, when);
    X509_STORE_CTX_set_flags(ctx, X509_V_FLAG_X509_STRICT);
    X509_VERIFY_PARAM *params = X509_STORE_CTX_get0_param(ctx);
    REQUIRE(params != NULL);
    X509_VERIFY_PARAM_set_hostflags(params, X509_CHECK_FLAG_NEVER_CHECK_SUBJECT);
    REQUIRE(X509_VERIFY_PARAM_set1_host(params, host, 0) == 1);

    int result = X509_verify_cert(ctx);
    int error = X509_STORE_CTX_get_error(ctx);
    if (error != expected)
        fprintf(stderr, "Expected %d, received %d (%s)\n", expected, error,
                X509_verify_cert_error_string(error));
    REQUIRE(result == (expected == X509_V_OK) && error == expected);
    if (result == 1) {
        // These exact objects must survive context teardown in the caller.
        // No alternate chain may silently supply the issuer for CT.
        STACK_OF(X509) *path = X509_STORE_CTX_get0_chain(ctx);
        REQUIRE(sk_X509_num(path) == 3);
        REQUIRE(sk_X509_value(path, 0) == leaf);
        REQUIRE(sk_X509_value(path, 1) == issuer);
        REQUIRE(sk_X509_value(path, 2) == root);
    }
    X509_STORE_CTX_free(ctx);
    sk_X509_free(untrusted);
    X509_STORE_free(store);
    ERR_clear_error();
}

int main(void)
{
    REQUIRE(OPENSSL_init_crypto(OPENSSL_INIT_NO_LOAD_CONFIG, NULL) == 1);
    REQUIRE(OPENSSL_version_major() == 3);
    printf("Headers %s, runtime %s\n", OPENSSL_VERSION_TEXT, OpenSSL_version(OPENSSL_VERSION));
    X509 *leaf = fixture(CHAINS "amazon/" HOST ".cer");
    X509 *issuer = fixture(CHAINS "amazon/e2m03.cer");
    X509 *root = fixture("tests/ct-reference/amazon-root-ca-3.der");
    X509 *other = fixture(CHAINS "tubitak/inter.der");
    X509 *unrelated = fixture(CHAINS "tubitak/subj.der");

    // Absence is distinct from a malformed or duplicated extension. This
    // unrelated leaf never receives trust under the Amazon root.
    int critical = 0;
    REQUIRE(X509_get_ext_d2i(unrelated, NID_ct_precert_scts, &critical, NULL) == NULL);
    REQUIRE(critical == -1);
    check_path(unrelated, issuer, root, HOST, at, X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT_LOCALLY);
    X509_free(unrelated);

    check_path(leaf, issuer, root, "wrong.invalid", at, X509_V_ERR_HOSTNAME_MISMATCH);
    check_path(leaf, issuer, root, HOST, 1746057600, X509_V_ERR_CERT_HAS_EXPIRED);
    check_path(leaf, NULL, root, HOST, at, X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT_LOCALLY);
    check_path(leaf, other, root, HOST, at, X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT_LOCALLY);
    check_path(leaf, issuer, NULL, HOST, at, X509_V_ERR_UNABLE_TO_GET_ISSUER_CERT_LOCALLY);
    check_path(leaf, issuer, root, HOST, at, X509_V_OK);
    puts("Historical server path verified. Six path controls rejected.");
    check_embedded(leaf, issuer, other, at);

    X509_free(other);
    X509_free(root);
    X509_free(issuer);
    X509_free(leaf);
    return EXIT_SUCCESS;
}

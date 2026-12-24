#include "checks.h"
#include <openssl/ct.h>
#include <string.h>

#define VECTORS "crates/tls/tests/receipts/"

// 2026-12-31 00:00:00.123 UTC, fixed by the generator for both receipts.
static const uint64_t issued = 1798675200123;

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

static STACK_OF(SCT) *embedded(X509 *leaf)
{
    int critical = -1;
    STACK_OF(SCT) *list = X509_get_ext_d2i(leaf, NID_ct_precert_scts, &critical, NULL);
    REQUIRE(critical == 0 && sk_SCT_num(list) == 2);
    return list;
}

static void expect(SCT *sct, X509 *leaf, X509 *issuer, CTLOG_STORE *logs,
                   uint64_t when, sct_validation_status_t expected)
{
    CT_POLICY_EVAL_CTX *ctx = CT_POLICY_EVAL_CTX_new();
    REQUIRE(ctx != NULL);
    CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE(ctx, logs);
    CT_POLICY_EVAL_CTX_set_time(ctx, when);
    REQUIRE(CT_POLICY_EVAL_CTX_set1_cert(ctx, leaf) == 1);
    REQUIRE(CT_POLICY_EVAL_CTX_set1_issuer(ctx, issuer) == 1);
    // An API error (-1) never counts as an expected rejection (0).
    REQUIRE(SCT_validate(sct, ctx) == (expected == SCT_VALIDATION_STATUS_VALID));
    REQUIRE(SCT_get_validation_status(sct) == expected);
    CT_POLICY_EVAL_CTX_free(ctx);
    ERR_clear_error();
}

// Compare OpenSSL's own precertificate encoding with the pinned bytes that
// the Rust test expects. Re-encoding is safe because the leaf is ours.
static void check_precert(X509 *leaf)
{
    X509 *copy = X509_dup(leaf);
    REQUIRE(copy != NULL);
    int index = X509_get_ext_by_NID(copy, NID_ct_precert_scts, -1);
    REQUIRE(index == 1);
    X509_EXTENSION_free(X509_delete_ext(copy, index));
    unsigned char *encoded = NULL, pinned[1024];
    int len = i2d_re_X509_tbs(copy, &encoded);
    BIO *file = BIO_new_file(VECTORS "precert.der", "rb");
    REQUIRE(file != NULL && BIO_read(file, pinned, sizeof pinned) == len);
    REQUIRE(memcmp(encoded, pinned, (size_t)len) == 0);
    BIO_free(file);
    OPENSSL_free(encoded);
    X509_free(copy);
}

int main(void)
{
    REQUIRE(OPENSSL_init_crypto(OPENSSL_INIT_NO_LOAD_CONFIG, NULL) == 1);
    X509 *leaf = fixture(VECTORS "leaf.der");
    X509 *issuer = fixture(VECTORS "issuer.der");
    X509 *other = fixture("crates/tls/tests/chains/tubitak/inter.der");
    CTLOG_STORE *logs = CTLOG_STORE_new();
    CTLOG_STORE *foreign = CTLOG_STORE_new();
    REQUIRE(logs && foreign);
    REQUIRE(CTLOG_STORE_load_file(logs, VECTORS "vector.cnf") == 1);
    REQUIRE(CTLOG_STORE_load_file(foreign, "tests/ct-reference/logs.cnf") == 1);
    check_precert(leaf);
    for (int i = 0; i < 2; i++) {
        STACK_OF(SCT) *list = embedded(leaf);
        STACK_OF(SCT) *donors = embedded(leaf);
        SCT *sct = sk_SCT_value(list, i);
        REQUIRE(SCT_get_timestamp(sct) == issued);
        // The first log uses ECDSA and the second RSA.
        REQUIRE(SCT_get_signature_nid(sct) ==
                (i ? NID_sha256WithRSAEncryption : NID_ecdsa_with_SHA256));
        expect(sct, leaf, issuer, logs, issued, SCT_VALIDATION_STATUS_VALID);
        expect(sct, leaf, issuer, logs, issued - 1, SCT_VALIDATION_STATUS_INVALID);
        expect(sct, leaf, other, logs, issued, SCT_VALIDATION_STATUS_INVALID);
        expect(sct, leaf, issuer, foreign, issued, SCT_VALIDATION_STATUS_UNKNOWN_LOG);

        // Mirror the Rust field changes on decoded copies of the receipt.
        SCT_set_timestamp(sct, issued + 1);
        expect(sct, leaf, issuer, logs, issued + 1, SCT_VALIDATION_STATUS_INVALID);
        SCT_set_timestamp(sct, issued);
        unsigned char *extensions = NULL;
        size_t len = SCT_get0_extensions(sct, &extensions);
        REQUIRE(len == (i ? 0 : 8));
        unsigned char *saved = OPENSSL_memdup(len ? extensions : (unsigned char *)"", len ? len : 1);
        REQUIRE(saved && SCT_set1_extensions(sct, (const unsigned char *)"", 1) == 1);
        expect(sct, leaf, issuer, logs, issued, SCT_VALIDATION_STATUS_INVALID);
        REQUIRE(SCT_set1_extensions(sct, saved, len) == 1);
        expect(sct, leaf, issuer, logs, issued, SCT_VALIDATION_STATUS_VALID);
        OPENSSL_free(saved);
        unsigned char *signature = NULL;
        len = SCT_get0_signature(sk_SCT_value(donors, 1 - i), &signature);
        REQUIRE(SCT_set1_signature(sct, signature, len) == 1);
        expect(sct, leaf, issuer, logs, issued, SCT_VALIDATION_STATUS_INVALID);
        SCT_LIST_free(donors);
        SCT_LIST_free(list);
    }
    puts("Synthetic ECDSA and RSA receipts verified. Six controls each rejected.");
    CTLOG_STORE_free(foreign);
    CTLOG_STORE_free(logs);
    X509_free(other);
    X509_free(issuer);
    X509_free(leaf);
    return EXIT_SUCCESS;
}

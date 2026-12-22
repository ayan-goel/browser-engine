#include "checks.h"
#include <openssl/ct.h>
#include <string.h>

static const char *const names[] = {"Argon2025h1", "Wyvern2025h1", "Yeti2025"};
static const uint64_t times[] = {1740188582790, 1740188582857, 1740188582866};

static STACK_OF(SCT) *embedded(X509 *leaf)
{
    // OpenSSL's list validator can succeed on an empty list. Require the
    // complete noncritical extension before testing its individual receipts.
    int critical = -1;
    STACK_OF(SCT) *list = X509_get_ext_d2i(leaf, NID_ct_precert_scts, &critical, NULL);
    REQUIRE(critical == 0 && sk_SCT_num(list) == 3);
    for (int i = 0; i < 3; i++) {
        SCT *sct = sk_SCT_value(list, i);
        REQUIRE(sct != NULL);
        // The extension determines the signed entry type, never the test result.
        REQUIRE(SCT_get_source(sct) == SCT_SOURCE_X509V3_EXTENSION);
        REQUIRE(SCT_get_log_entry_type(sct) == CT_LOG_ENTRY_TYPE_PRECERT);
    }
    return list;
}

static void expect(SCT *sct, X509 *leaf, X509 *issuer, CTLOG_STORE *logs,
                   uint64_t when, sct_validation_status_t expected)
{
    // The caller owns both certificates and keeps the borrowed store alive.
    // A fresh context prevents the controls from retaining a previous issuer.
    CT_POLICY_EVAL_CTX *ctx = CT_POLICY_EVAL_CTX_new();
    REQUIRE(ctx != NULL);
    CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE(ctx, logs);
    CT_POLICY_EVAL_CTX_set_time(ctx, when);
    REQUIRE(CT_POLICY_EVAL_CTX_set1_cert(ctx, leaf) == 1);
    REQUIRE(CT_POLICY_EVAL_CTX_set1_issuer(ctx, issuer) == 1);

    int result = SCT_validate(sct, ctx);
    // An API error (-1) never counts as an expected rejection (0).
    REQUIRE(result == (expected == SCT_VALIDATION_STATUS_VALID));
    REQUIRE(SCT_get_validation_status(sct) == expected);
    CT_POLICY_EVAL_CTX_free(ctx);
    ERR_clear_error();
}

void check_embedded(X509 *leaf, X509 *issuer, X509 *other, time_t at)
{
    uint64_t when = (uint64_t)at * 1000;
    CTLOG_STORE *logs = CTLOG_STORE_new();
    CTLOG_STORE *empty = CTLOG_STORE_new();
    REQUIRE(logs && empty);
    REQUIRE(CTLOG_STORE_load_file(logs, "tests/ct-reference/logs.cnf") == 1);
    STACK_OF(SCT) *original = embedded(leaf);
    STACK_OF(SCT) *changed = embedded(leaf);
    for (int i = 0; i < 3; i++) {
        SCT *sct = sk_SCT_value(original, i);
        unsigned char *id = NULL;
        size_t len = SCT_get0_log_id(sct, &id);
        REQUIRE(id && len == 32 && SCT_get_timestamp(sct) == times[i]);
        const CTLOG *log = CTLOG_STORE_get0_log_by_id(logs, id, len);
        REQUIRE(log && strcmp(CTLOG_get0_name(log), names[i]) == 0);
        expect(sct, leaf, issuer, logs, when, SCT_VALIDATION_STATUS_VALID);
        expect(sct, leaf, issuer, empty, when, SCT_VALIDATION_STATUS_UNKNOWN_LOG);
        expect(sct, leaf, other, logs, when, SCT_VALIDATION_STATUS_INVALID);
        expect(sct, leaf, issuer, logs, times[i] - 1, SCT_VALIDATION_STATUS_INVALID);
        expect(sct, leaf, issuer, logs, times[i], SCT_VALIDATION_STATUS_VALID);

        // Substitute another real signature only in a decoded copy. The verified
        // certificate, precertificate input, log ID and timestamp stay fixed.
        SCT *copy = sk_SCT_value(changed, i);
        SCT *donor = sk_SCT_value(original, (i + 1) % 3);
        unsigned char *signature = NULL;
        size_t size = SCT_get0_signature(donor, &signature);
        REQUIRE(signature && size > 0);
        REQUIRE(SCT_set1_signature(copy, signature, size) == 1);
        expect(copy, leaf, issuer, logs, when, SCT_VALIDATION_STATUS_INVALID);
        expect(sct, leaf, issuer, logs, when, SCT_VALIDATION_STATUS_VALID);
        printf("%s verified. Rejected empty store, wrong issuer, early time "
               "and swapped signature.\n", names[i]);
    }
    SCT_LIST_free(changed);
    SCT_LIST_free(original);
    CTLOG_STORE_free(empty);
    CTLOG_STORE_free(logs);
}

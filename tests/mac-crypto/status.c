#include "../ct-reference/checks.h"
#include <limits.h>
#include <mach-o/dyld.h>
#include <string.h>
#include <unistd.h>

int historical(void);

#define DATA "tests/mac-crypto/fixtures/"
enum verdict { GOOD, WRONG_ISSUER, BAD_SIGNATURE, FUTURE, EXPIRED, STALE, REVOKED };
static const time_t issue = 1798761600;
static const time_t day = 86400;

static void end_of_input(BIO *file)
{
    unsigned char extra;
    REQUIRE(BIO_read(file, &extra, 1) == 0 && BIO_eof(file));
    BIO_free(file);
}

static X509 *certificate(const char *path)
{
    BIO *file = BIO_new_file(path, "rb");
    REQUIRE(file);
    X509 *cert = d2i_X509_bio(file, NULL);
    REQUIRE(cert);
    end_of_input(file);
    return cert;
}

static X509_CRL *read_list(const char *path)
{
    BIO *file = BIO_new_file(path, "rb");
    REQUIRE(file);
    X509_CRL *list = d2i_X509_CRL_bio(file, NULL);
    REQUIRE(list);
    end_of_input(file);
    return list;
}

// ASN1_TIME_compare also reports parse errors. Do not treat -2 as
// a date before the boundary or compare against the machine clock.
static int compare(const ASN1_TIME *date, time_t at)
{
    ASN1_TIME *boundary = ASN1_TIME_set(NULL, at);
    REQUIRE(boundary);
    int order = ASN1_TIME_compare(date, boundary);
    REQUIRE(order >= -1 && order <= 1);
    ASN1_TIME_free(boundary);
    return order;
}

static enum verdict check(X509_CRL *list, X509 *signer, X509 *subject, time_t at)
{
    // These pinned fixtures have one direct, unpartitioned list per CA.
    // The preceding webpki check establishes the selected path and usage.
    X509_NAME *name = X509_get_subject_name(signer);
    if (X509_NAME_cmp(X509_CRL_get_issuer(list), name) != 0 ||
        X509_NAME_cmp(X509_get_issuer_name(subject), name) != 0)
        return WRONG_ISSUER;
    EVP_PKEY *key = X509_get0_pubkey(signer);
    REQUIRE(key != NULL);
    int verified = X509_CRL_verify(list, key);
    REQUIRE(verified == 0 || verified == 1);
    if (!verified) {
        ERR_clear_error();
        return BAD_SIGNATURE;
    }

    // Only authenticated timestamps participate. Reject the exact expiry
    // and age boundaries even when the other cutoff has time remaining.
    const ASN1_TIME *start = X509_CRL_get0_lastUpdate(list);
    const ASN1_TIME *end = X509_CRL_get0_nextUpdate(list);
    REQUIRE(start && end && ASN1_TIME_check(start) && ASN1_TIME_check(end));
    REQUIRE(ASN1_TIME_compare(start, end) == -1 && at >= day);
    if (compare(start, at) > 0)
        return FUTURE;
    if (compare(end, at) <= 0)
        return EXPIRED;
    if (compare(start, at - day) <= 0)
        return STALE;
    X509_REVOKED *entry = NULL;
    int matched = X509_CRL_get0_by_cert(list, &entry, subject);
    REQUIRE(matched == 0 || matched == 1);
    return matched ? REVOKED : GOOD;
}

int main(void)
{
    REQUIRE(OPENSSL_init_crypto(OPENSSL_INIT_NO_LOAD_CONFIG, NULL) == 1);
    REQUIRE(OPENSSL_VERSION_MAJOR == 3 && OPENSSL_VERSION_MINOR == 6 && OPENSSL_VERSION_PATCH == 2);
    REQUIRE(OpenSSL_version_num() == OPENSSL_VERSION_NUMBER);
    // App Sandbox resets the launch directory. Bind relative fixture
    // reads to the signed bundle instead of trusting the caller's cwd.
    char path[PATH_MAX];
    uint32_t size = sizeof path;
    REQUIRE(_NSGetExecutablePath(path, &size) == 0);
    const char suffix[] = "/MacOS/Check";
    size_t length = strlen(path);
    REQUIRE(length >= sizeof suffix && path[0] == '/');
    char *tail = path + length - (sizeof suffix - 1);
    REQUIRE(strcmp(tail, suffix) == 0);
    *tail = '\0';
    REQUIRE(chdir(path) == 0 && chdir("Resources") == 0);
    REQUIRE(historical() == EXIT_SUCCESS);

    X509 *leaf = certificate(DATA "leaf.der");
    X509 *issuer = certificate(DATA "issuer.der");
    X509 *root = certificate(DATA "root.der");
    X509_CRL *a = read_list(DATA "issuer-list.der");
    X509_CRL *b = read_list(DATA "root-list.der");
    X509_CRL *future = read_list(DATA "future.der");
    X509_CRL *short_list = read_list(DATA "short.der");
    X509_CRL *wrong = read_list(DATA "wrong-key.der");
    X509_CRL *revoked = read_list(DATA "revoked.der");

    REQUIRE(check(a, issuer, leaf, issue) == GOOD);
    REQUIRE(check(b, root, issuer, issue) == GOOD);
    REQUIRE(compare(X509_CRL_get0_lastUpdate(a), issue) == 0);
    REQUIRE(compare(X509_CRL_get0_nextUpdate(a), issue + 2 * day) == 0);
    REQUIRE(compare(X509_CRL_get0_lastUpdate(b), issue) == 0);
    REQUIRE(compare(X509_CRL_get0_nextUpdate(b), issue + 2 * day) == 0);
    REQUIRE(check(a, issuer, leaf, issue + day - 1) == GOOD);
    REQUIRE(check(a, issuer, leaf, issue + day) == STALE);
    REQUIRE(check(b, root, issuer, issue + day) == STALE);
    REQUIRE(check(future, issuer, leaf, issue) == FUTURE);
    REQUIRE(check(future, issuer, leaf, issue + 1) == GOOD);
    REQUIRE(check(short_list, issuer, leaf, issue + 59) == GOOD);
    REQUIRE(check(short_list, issuer, leaf, issue + 60) == EXPIRED);
    REQUIRE(check(wrong, issuer, leaf, issue) == BAD_SIGNATURE);
    REQUIRE(check(b, issuer, leaf, issue) == WRONG_ISSUER);
    REQUIRE(check(revoked, issuer, leaf, issue) == REVOKED);
    puts("Both CRL signatures and dates matched. Future, stale, expired, wrong key, swapped and revoked refused.");

    X509_CRL_free(revoked);
    X509_CRL_free(wrong);
    X509_CRL_free(short_list);
    X509_CRL_free(future);
    X509_CRL_free(b);
    X509_CRL_free(a);
    X509_free(root);
    X509_free(issuer);
    X509_free(leaf);
    return EXIT_SUCCESS;
}

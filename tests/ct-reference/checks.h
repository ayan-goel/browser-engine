#ifndef CT_REFERENCE_CHECKS_H
#define CT_REFERENCE_CHECKS_H

#include <openssl/err.h>
#include <openssl/x509v3.h>
#include <stdio.h>
#include <stdlib.h>

// Fail the whole fixture run on setup errors too. These checks must survive NDEBUG.
#define REQUIRE(test) do {                                                  \
    if (!(test)) {                                                          \
        fprintf(stderr, "%s:%d: failed %s\n", __FILE__, __LINE__, #test);  \
        ERR_print_errors_fp(stderr);                                        \
        exit(EXIT_FAILURE);                                                 \
    }                                                                       \
} while (0)

void check_embedded(X509 *leaf, X509 *issuer, X509 *other, time_t at);

#endif

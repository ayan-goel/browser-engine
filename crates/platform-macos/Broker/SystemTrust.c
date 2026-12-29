// Public Security.framework APIs only. The signed broker worker passes
// the exact DNS name, leaf and intermediates already checked by webpki.
#include <CoreFoundation/CoreFoundation.h>
#include <Security/Security.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>

typedef struct {
    const uint8_t *data;
    size_t len;
} Bytes;

static SecCertificateRef certificate(Bytes bytes) {
    if (!bytes.data || !bytes.len || bytes.len > UINT16_MAX) return NULL;
    CFDataRef data = CFDataCreate(NULL, bytes.data, (CFIndex)bytes.len);
    if (!data) return NULL;
    SecCertificateRef cert = SecCertificateCreateWithData(NULL, data);
    CFRelease(data);
    return cert;
}

static bool accepted(SecTrustRef trust) {
    // INVARIANT: Disable issuer fetching and check the setting before
    // any evaluation or result query. Revocation has its own policy below.
    Boolean allowed = true;
    if (SecTrustSetNetworkFetchAllowed(trust, false) != errSecSuccess ||
        SecTrustGetNetworkFetchAllowed(trust, &allowed) != errSecSuccess || allowed)
        return false;
    SecTrustResultType result = kSecTrustResultInvalid;
    if (!SecTrustEvaluateWithError(trust, NULL) ||
        SecTrustGetTrustResult(trust, &result) != errSecSuccess ||
        result != kSecTrustResultUnspecified)
        return false;

    // Require actual CT qualification. An exception or an absent value
    // cannot stand in for Apple's positive result on a public chain.
    CFDictionaryRef info = SecTrustCopyResult(trust);
    if (!info) return false;
    bool ct = CFDictionaryGetValue(info, kSecTrustCertificateTransparency) == kCFBooleanTrue;
    CFRelease(info);
    return ct;
}

static size_t copy_anchor(CFArrayRef path, const Bytes *chain, size_t count,
                          uint8_t *output, size_t capacity) {
    // A locally cached intermediate may not silently change the path.
    // Rust checks the final anchor's subject and key against its own root.
    if (!path || CFArrayGetCount(path) != (CFIndex)count + 1) return 0;
    for (size_t i = 0; i <= count; i++) {
        SecCertificateRef cert = (SecCertificateRef)CFArrayGetValueAtIndex(path, (CFIndex)i);
        CFDataRef der = SecCertificateCopyData(cert);
        if (!der) return 0;
        size_t length = (size_t)CFDataGetLength(der);
        const uint8_t *bytes = CFDataGetBytePtr(der);
        if (i == count) {
            bool fits = length && length <= capacity;
            if (fits) memcpy(output, bytes, length);
            CFRelease(der);
            return fits ? length : 0;
        }
        bool same = chain[i].len == length && !memcmp(chain[i].data, bytes, length);
        CFRelease(der);
        if (!same) return 0;
    }
    return 0;
}

size_t browser_system_anchor(Bytes name, const Bytes *chain, size_t count,
                             uint8_t *output, size_t capacity) {
    if (!name.data || !name.len || name.len > 253 || memchr(name.data, 0, name.len) ||
        !chain || !count || count > 8 || !output || !capacity) return 0;

    size_t length = 0;
    CFArrayRef path = NULL, policies = NULL;
    SecTrustRef trust = NULL;
    SecPolicyRef ssl = NULL, revocation = NULL;
    CFStringRef dns = CFStringCreateWithBytes(NULL, name.data, (CFIndex)name.len,
                                             kCFStringEncodingASCII, false);
    CFMutableArrayRef certs = CFArrayCreateMutable(NULL, 0, &kCFTypeArrayCallBacks);
    if (!dns || !certs) goto cleanup;
    for (size_t i = 0; i < count; i++) {
        SecCertificateRef cert = certificate(chain[i]);
        if (!cert) goto cleanup;
        CFArrayAppendValue(certs, cert);
        CFRelease(cert);
    }

    ssl = SecPolicyCreateSSL(true, dns);
    // Consult available local status without initiating OCSP, CRL or
    // missing-issuer traffic. macOS decides whether it needs more evidence.
    revocation = SecPolicyCreateRevocation(kSecRevocationUseAnyAvailableMethod |
                                           kSecRevocationNetworkAccessDisabled);
    if (!ssl || !revocation) goto cleanup;
    const void *items[] = {ssl, revocation};
    policies = CFArrayCreate(NULL, items, 2, &kCFTypeArrayCallBacks);
    if (!policies || SecTrustCreateWithCertificates(certs, policies, &trust) != errSecSuccess ||
        !trust || !accepted(trust)) goto cleanup;
    path = SecTrustCopyCertificateChain(trust);
    length = copy_anchor(path, chain, count, output, capacity);
cleanup:
    if (path) CFRelease(path);
    if (trust) CFRelease(trust);
    if (policies) CFRelease(policies);
    if (ssl) CFRelease(ssl);
    if (revocation) CFRelease(revocation);
    if (certs) CFRelease(certs);
    if (dns) CFRelease(dns);
    return length;
}

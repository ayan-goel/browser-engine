// The test owns these inputs. No fixture entry point enters the signed worker.
#include "Adapter.h"
#include "../../crates/platform-macos/Broker/SystemTrust.c"

bool adapter_controls(const uint8_t *leaf, size_t leaf_len,
                      const uint8_t *issuer, size_t issuer_len,
                      const uint8_t *root, size_t root_len) {
    Bytes input[] = {{leaf, leaf_len}, {issuer, issuer_len}, {root, root_len}};
    uint8_t output[4096];
    CFMutableArrayRef path = CFArrayCreateMutable(NULL, 0, &kCFTypeArrayCallBacks);
    if (!path || !root_len || root_len > sizeof(output)) return false;
    for (size_t i = 0; i < 3; ++i) {
        SecCertificateRef cert = certificate(input[i]);
        if (!cert) {
            CFRelease(path);
            return false;
        }
        CFArrayAppendValue(path, cert);
        CFRelease(cert);
    }

    // The exact path fits. Dropping, substituting or truncating any
    // certificate must never return an anchor, even the same root.
    Bytes changed[] = {input[0], input[0]};
    bool match = copy_anchor(path, input, 2, output, sizeof(output)) == root_len &&
        memcmp(output, root, root_len) == 0 &&
        !copy_anchor(path, input, 1, output, sizeof(output)) &&
        !copy_anchor(path, changed, 2, output, sizeof(output)) &&
        !copy_anchor(path, input, 2, output, root_len - 1);
    CFRelease(path);

    // The historical server leaf has expired. The production verifier
    // uses the actual system clock and must never approve this path.
    const uint8_t host[] = "valid.rootca3.demo.amazontrust.com";
    Bytes dns = {host, sizeof(host) - 1};
    return match && !browser_system_anchor(dns, input, 2, output, sizeof(output)) &&
        !browser_system_anchor(dns, input, 0, output, sizeof(output)) &&
        !browser_system_anchor(dns, input, 9, output, sizeof(output));
}

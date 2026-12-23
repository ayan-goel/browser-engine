#include "launch.h"
#include <CoreFoundation/CoreFoundation.h>
#include <Security/Security.h>
#include <stdio.h>

int32_t check_guest(pid_t child, const char *role, const char *hash) {
    // Both substitutions are compile-time constants sealed by the owner.
    // Never learn an expected value by inspecting the selected child.
    CFStringRef rule = CFStringCreateWithFormat(NULL, NULL,
        CFSTR("identifier \"%s\" and cdhash H\"%s\""), role, hash);
    if (!rule) return errSecAllocate;
    SecRequirementRef requirement = NULL;
    OSStatus result = SecRequirementCreateWithString(rule, 0, &requirement);
    CFRelease(rule);
    if (result) {
        fprintf(stderr, "requirement failed: %d\n", (int)result);
        return errSecParam;
    }

    CFNumberRef pid = CFNumberCreate(NULL, kCFNumberIntType, &child);
    const void *keys[] = {kSecGuestAttributePid};
    const void *values[] = {pid};
    CFDictionaryRef attributes = pid ? CFDictionaryCreate(NULL, keys, values, 1,
        &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks) : NULL;
    if (pid) CFRelease(pid);
    SecCodeRef guest = NULL;
    result = attributes ? SecCodeCopyGuestWithAttributes(NULL, attributes, 0, &guest)
                        : errSecAllocate;
    if (attributes) CFRelease(attributes);
    if (result) {
        // Only validation can earn a negative receipt. Distinguish inability
        // to locate a guest from rejection of that guest's signing pins.
        fprintf(stderr, "guest lookup failed: %d\n", (int)result);
        result = errSecParam;
    } else {
        result = SecCodeCheckValidity(guest, kSecCSNoNetworkAccess, requirement);
        CFRelease(guest);
    }
    CFRelease(requirement);
    return result;
}

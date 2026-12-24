#include "owner.h"
#include <Security/Security.h>

static SecRequirementRef requirement(const char *rule) {
    CFStringRef text = CFStringCreateWithCString(NULL, rule, kCFStringEncodingUTF8);
    SecRequirementRef result = NULL;
    if (text && SecRequirementCreateWithString(text, 0, &result)) result = NULL;
    if (text) CFRelease(text);
    return result;
}

int32_t check_static(const char *path, const char *rule) {
    SecRequirementRef wanted = requirement(rule);
    CFURLRef url = CFURLCreateFromFileSystemRepresentation(NULL, (const UInt8 *)path,
                                                           (CFIndex)strlen(path), false);
    SecStaticCodeRef code = NULL;
    OSStatus result = wanted && url ? SecStaticCodeCreateWithPath(url, 0, &code) : errSecParam;
    if (!result) {
        result = SecStaticCodeCheckValidity(code, kSecCSStrictValidate | kSecCSNoNetworkAccess,
                                            wanted);
    }
    if (code) CFRelease(code);
    if (url) CFRelease(url);
    if (wanted) CFRelease(wanted);
    return result;
}

int32_t check_running(pid_t pid, const char *rule) {
    // Unreaped, this number cannot name any other process. The kernel
    // reports the image that is loaded, not whatever the path holds now.
    SecRequirementRef wanted = requirement(rule);
    CFNumberRef number = CFNumberCreate(NULL, kCFNumberIntType, &pid);
    const void *keys[] = {kSecGuestAttributePid}, *values[] = {number};
    CFDictionaryRef query = CFDictionaryCreate(NULL, keys, values, 1,
        &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
    SecCodeRef code = NULL;
    OSStatus result = wanted && query ? SecCodeCopyGuestWithAttributes(NULL, query, 0, &code)
                                      : errSecParam;
    if (!result) result = SecCodeCheckValidity(code, kSecCSNoNetworkAccess, wanted);
    if (code) CFRelease(code);
    if (query) CFRelease(query);
    if (number) CFRelease(number);
    if (wanted) CFRelease(wanted);
    return result;
}

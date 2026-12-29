#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// A serial owner must consume each handle once with broker_release.
// The poll callback and both byte ranges are borrowed only for the call.
// The output buffer must hold 8192 + 1048576 bytes, URL first.
typedef struct BrokerDocument BrokerDocument;
typedef struct {
    uint32_t status;
    uint16_t http_status, media;
    uint8_t style_blocks;
    size_t url_length, body_length;
} BrokerResult;

// The path and the check are fixed for the life of the service. Every child
// waits, paused, until confirm accepts the process with that number.
bool broker_configure(const char *executable, bool (*confirm)(int32_t));
// Only the signed HTTPS service passes its private Library directory.
bool broker_configure_https(const char *executable, const char *library, bool (*confirm)(int32_t));
BrokerDocument *broker_document(uint64_t tab, uint64_t document);
BrokerResult broker_exchange(BrokerDocument *owner, uint64_t operation, uint8_t role,
                             const uint8_t *name, size_t length, uint8_t *output,
                             int32_t (*poll)(void *, bool), void *context);
bool broker_release(BrokerDocument *owner);

// Test builds only. See Renderer/Launcher/LaunchCounts.h.
#ifdef LAUNCH_COUNTS
typedef struct {
    uint32_t started, gone, most;
} BrokerCounts;
BrokerCounts broker_counts(void);
#endif

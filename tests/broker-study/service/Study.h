#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

typedef struct StudyTab StudyTab;

// Return a value copy so Swift never retains a pointer into a Rust receipt.
typedef struct {
    int32_t status;
    size_t url_size;
    size_t body_size;
    uint8_t url[64];
    uint8_t body[2048];
} StudyReply;

StudyTab *study_open(const char *executable, uint64_t owner);
// Synchronous callback using the caller's clock. Return 0 for live,
// 1 for Stop, 2 for expiry and any other value for a failed control.
typedef int32_t (*StudyPoll)(void *context, bool partial);
StudyReply study_exchange(StudyTab *tab, uint64_t document, int32_t action,
                          StudyPoll poll, void *context);
// Consumes the handle even when cleanup could not be confirmed.
bool study_close(StudyTab *tab);

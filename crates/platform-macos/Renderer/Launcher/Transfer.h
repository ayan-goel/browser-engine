#pragma once
#include <errno.h>
#include <poll.h>
#include <stdbool.h>
#include <stdint.h>
#include <time.h>
#include <unistd.h>

static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC); }

typedef struct {
    uint64_t deadline;
    int caller;
    bool stopped;
    bool invalid;
} Transfer;

// The application owns the only writer. A hangup retires work even
// while XPC invalidation is queued behind a synchronous render call.
static bool active(Transfer *transfer) {
    if (transfer->stopped || transfer->invalid || now() >= transfer->deadline) return false;
    if (transfer->caller < 0) return true;
    struct pollfd item = {.fd = transfer->caller, .events = POLLIN};
    int result;
    do {
        result = poll(&item, 1, 0);
    } while (result < 0 && errno == EINTR && now() < transfer->deadline);
    if (result > 0 && (item.revents & (POLLIN | POLLHUP)) &&
        !(item.revents & (POLLERR | POLLNVAL))) {
        uint8_t byte;
        transfer->stopped = read(transfer->caller, &byte, 1) == 0;
    }
    // Latch forbidden data and I/O errors. The read above may consume
    // the only evidence of a violation before the final check at reap.
    if (result != 0 && !transfer->stopped) transfer->invalid = true;
    return result == 0 && now() < transfer->deadline;
}

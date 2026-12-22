#pragma once
#include <errno.h>
#include <poll.h>
#include <stdbool.h>
#include <stdint.h>
#include <time.h>
#include <unistd.h>

#include "Transfer.h"

static bool collect_active(int fd, uint8_t *output, size_t expected, Transfer *transfer, bool require_eof) {
    size_t used = 0;
    struct pollfd reader = {.fd = fd, .events = POLLIN};
    while (active(transfer)) {
        // Only the progress writer stays open until cancellation. Verify
        // its EOF separately after reap, without accepting any trailing byte.
        if (!require_eof && used == expected) return true;
        int ready = poll(&reader, 1, 5);
        if (ready < 0 && errno != EINTR) return false;
        if (ready <= 0) continue;
        uint8_t extra;
        ssize_t count = used == expected ? read(fd, &extra, 1)
                                         : read(fd, output + used, expected - used);
        if (count == 0) return require_eof && used == expected;
        if (count < 0 || used == expected) return false;
        used += (size_t)count;
    }
    return false;
}

static bool collect(int fd, uint8_t *output, size_t expected, uint64_t deadline, bool require_eof) {
    Transfer transfer = {.deadline = deadline, .caller = -1};
    return collect_active(fd, output, expected, &transfer, require_eof);
}

static bool checkpoint(int fd, uint64_t deadline) {
    // Both endpoints are arm64 Darwin. The wrapper emits exactly two
    // little-endian pixel counts from the same suspended guest invocation.
    uint32_t pixels[2];
    return collect(fd, (uint8_t *)pixels, sizeof pixels, deadline, false) &&
           pixels[0] > 0 && pixels[0] < pixels[1] && pixels[1] < 320 * 240;
}

#pragma once
#include "Collect.h"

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

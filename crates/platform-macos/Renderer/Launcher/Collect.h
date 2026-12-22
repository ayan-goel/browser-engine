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
        // A fixed header or progress count is a prefix. The owner must
        // still verify EOF at the final boundary of the same stream.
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

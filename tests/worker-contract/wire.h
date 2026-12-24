#pragma once
#include "policy.h"
#include <errno.h>
#include <fcntl.h>
#include <time.h>
#include <unistd.h>

enum { PAGE = 4096 };
static const uint64_t ms = 1000000;

// Both ends share one ABI and stay below PIPE_BUF per write, so a short
// write is a failure rather than a retry.
typedef struct {
    Ticket ticket;
    unsigned char page[PAGE];
} Request;

typedef struct {
    Ticket ticket;
    uint32_t sum;
    char marker, pad[3];
} Reply;

static inline uint64_t now(void) {
    return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
}

static inline uint32_t checksum(const unsigned char *page) {
    uint32_t sum = 0;
    for (size_t i = 0; i < PAGE; i++) sum = sum * 31 + page[i];
    return sum;
}

// Returns bytes received before EOF or the deadline.
static inline size_t receive(int fd, void *data, size_t length, uint64_t until) {
    size_t used = 0;
    while (used < length) {
        ssize_t count = read(fd, (char *)data + used, length - used);
        if (count > 0) used += (size_t)count;
        else if (!count || (errno != EAGAIN && errno != EINTR) || now() >= until) break;
        else usleep(100);
    }
    return used;
}

#pragma once
#include "gate.h"
#include <errno.h>
#include <fcntl.h>
#include <time.h>
#include <unistd.h>

enum { PAGE = 3 };
static const uint64_t ms = 1000000;

typedef struct {
    uint64_t operation, until;
} Assignment;

typedef struct {
    char kind;
    unsigned char calls, bytes, value;
} Event;

static inline uint64_t now(void) {
    return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
}

static inline bool nonblocking(int fd) {
    return fcntl(fd, F_SETFL, O_NONBLOCK) == 0;
}

// All sends are single writes well below PIPE_BUF to private
// pipes. A short or blocked write fails the trial without replay.
static inline bool send_bytes(int fd, const void *data, size_t length) {
    return write(fd, data, length) == (ssize_t)length;
}

enum Result { FULL, END, PARTIAL, EXPIRED, ERROR_IO };

static inline enum Result receive(int fd, void *data, size_t length, uint64_t until) {
    unsigned char *cursor = data;
    while (now() < until) {
        ssize_t count = read(fd, cursor, length);
        // A partial header is evidence of input. It must never pass a
        // case that requires the parent to have sent nothing at all.
        if (!count) return cursor == data ? END : PARTIAL;
        if (count > 0) {
            cursor += count;
            length -= count;
            if (!length) return now() < until ? FULL : EXPIRED;
        } else {
            if (errno != EINTR && errno != EAGAIN) return ERROR_IO;
            // Keep the same absolute budget across partial and interrupted
            // reads. A short pause avoids spinning during the timeout case.
            usleep(1000);
        }
    }
    return EXPIRED;
}

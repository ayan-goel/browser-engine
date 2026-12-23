#pragma once
#include "Child.h"
#include "Transfer.h"
#include <fcntl.h>

static inline bool send_packet(int fd, const uint8_t *data, size_t length, Transfer *transfer) {
    // A request can exceed the kernel pipe buffer. Nonblocking writes keep
    // a slow or exited reader inside the same deadline as output and reap.
    int flags = fcntl(fd, F_GETFL);
    if (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0 ||
        fcntl(fd, F_SETNOSIGPIPE, 1) < 0) return false;
    struct pollfd writer = {.fd = fd, .events = POLLOUT};
    size_t sent = 0;
    while (sent < length && active(transfer)) {
        int ready = poll(&writer, 1, 5);
        if (ready < 0 && errno == EINTR) continue;
        if (ready == 0) continue;
        if (ready < 0 || !(writer.revents & POLLOUT)) return false;
        ssize_t n = write(fd, data + sent, length - sent);
        if (n < 0 && (errno == EINTR || errno == EAGAIN)) continue;
        if (n <= 0) return false;
        sent += (size_t)n;
    }
    return sent == length;
}

static inline bool within_budget(const Measurement *sample) {
    return sample->peak_bytes > 0 && sample->peak_bytes <= (256L << 20) &&
           sample->cpu_us >= 0 && sample->cpu_us <= 3000000L;
}

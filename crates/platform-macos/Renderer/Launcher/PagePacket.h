#pragma once
#include "Child.h"
#include "Collect.h"
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

enum { Header = 32, MaxRequest = Header + (14 << 20), MinRequest = Header + 13, Scaled = 9, Panned = 10,
       Script = 12 };

static bool raster(RenderJob job) { return job.mode == 3 || job.mode == Scaled || job.mode == Panned; }

static bool reader(int fd) {
    struct stat info;
    int flags = fcntl(fd, F_GETFL);
    return fd >= 3 && flags >= 0 && (flags & O_ACCMODE) == O_RDONLY &&
           !fstat(fd, &info) && S_ISFIFO(info.st_mode) &&
           !fcntl(fd, F_SETFL, flags | O_NONBLOCK);
}

static bool valid_call(RenderJob job, size_t count, uint64_t deadline) {
    uint64_t begin = now();
    size_t prefix = job.mode == Panned ? 5 : job.mode == Scaled ? 1 : 0;
    return job.tab && job.document && job.request &&
           (job.mode == 1 || job.mode == 2 || job.mode == Script || raster(job)) &&
           count >= MinRequest + prefix && count <= MaxRequest &&
           begin < deadline && deadline - begin <= 12000000000ULL;
}

// The supported arm64 Darwin host is little-endian. Fields on the wire
// are unaligned, so use byte comparisons and memcpy instead of casts.
static bool matches(RenderJob job, const uint8_t *bytes) {
    return bytes[0] == 'B' && bytes[1] == 'E' && bytes[2] == 4 &&
           !memcmp(bytes + 4, &job.tab, 8) && !memcmp(bytes + 12, &job.document, 8) &&
           !memcmp(bytes + 20, &job.request, 8);
}

static size_t payload(const uint8_t *bytes) {
    uint32_t length;
    memcpy(&length, bytes + 28, sizeof length);
    return length;
}

static bool request_matches(RenderJob job, const uint8_t *bytes, size_t count) {
    return matches(job, bytes) && bytes[3] == job.mode && payload(bytes) == count - Header;
}

static uint8_t *receive_body(int fd, const uint8_t *header, Transfer *transfer) {
    size_t length = payload(header);
    uint8_t *bytes = malloc(Header + length);
    if (!bytes) return NULL;
    memcpy(bytes, header, Header);
    if (collect_active(fd, bytes + Header, length, transfer, true) && active(transfer))
        return bytes;
    free(bytes);
    return NULL;
}

static uint8_t *receive_reply(RenderJob job, int fd, Transfer *transfer) {
    uint8_t header[Header];
    if (!reader(fd) || !collect_active(fd, header, Header, transfer, false) ||
        !matches(job, header)) return NULL;
    // The launcher does not parse a window from the request. Bound by
    // role here, then Rust checks against the client's exact window.
    if (job.mode == Script) {
        // A list of files, a document or an empty answer. Rust checks each.
        if (header[3] < 13 || header[3] > 15 || payload(header) > (2 << 20)) return NULL;
        return receive_body(fd, header, transfer);
    }
    size_t limit = raster(job) ? 14 + 512 + (16 << 20) + (512 << 10) : 128 * (2 + 2048);
    unsigned tag = job.mode == Panned ? 11 : raster(job) ? 6 : job.mode + 3;
    if (header[3] == 7 || header[3] == 8) {
        if (payload(header) != 0) return NULL;
    } else if (header[3] != tag || payload(header) > limit) {
        return NULL;
    }
    return receive_body(fd, header, transfer);
}

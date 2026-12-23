#pragma once
#include "pipe.h"

typedef enum {
    EARLY, PARTIAL_JOB, WRONG_ROLE, WRONG_HASH, STALE, FOREIGN, MALFORMED, TRUNCATED, LATE,
    REPEAT, REVOKE, TIMEOUT, RELEASE
} Trial;

typedef struct {
    pid_t pid;
    int control, output, page;
    uint64_t deadline;
    int32_t validation;
    char trace[4];
    unsigned early, reads, writes, received;
} Child;

bool exchange(Child *child, Trial trial);

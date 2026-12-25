#pragma once
#include <stdint.h>

// Test builds only. The owner records what it did, since a process listing
// can miss a worker that lives for a few milliseconds. Ordinary builds
// contain neither the counters nor a way to ask for them.
#ifdef LAUNCH_COUNTS
typedef struct {
    uint32_t started, gone, most;
} LaunchCounts;
LaunchCounts page_launch_counts(void);
#endif

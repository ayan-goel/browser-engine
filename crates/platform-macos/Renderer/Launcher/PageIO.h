#pragma once
#include "PageChild.h"
#include "PacketIO.h"

// The start block borrows all three pipe ends until it returns. It may
// look at the owner's reply end and must never read it. Zero refuses
// admission. A negative value retires a rejected launch without
// a PID. Every positive PID requires exactly one synchronous finish.
typedef struct {
    int input, output, reply;
} PageEnds;
typedef pid_t (^PageStart)(Transfer *transfer, PageEnds ends, char *mode);
typedef int32_t (^PageFinish)(Transfer *transfer, bool complete);

PageRun page_exchange(RenderJob job, const uint8_t *bytes, size_t count,
                      uint64_t deadline, int caller, void (^sent)(void),
                      PageStart launch, PageFinish finish);

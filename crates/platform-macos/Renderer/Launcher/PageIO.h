#pragma once
#include "PageChild.h"
#include "PacketIO.h"

// The start block borrows the child pipe ends until it returns. Zero
// refuses admission. A negative value retires a rejected launch without
// a PID. Every positive PID requires exactly one synchronous finish.
typedef pid_t (^PageStart)(int input, int output, char *mode);
typedef int32_t (^PageFinish)(Transfer *transfer, bool complete);

PageRun page_exchange(RenderJob job, const uint8_t *bytes, size_t count,
                      uint64_t deadline, int caller, void (^sent)(void),
                      PageStart launch, PageFinish finish);

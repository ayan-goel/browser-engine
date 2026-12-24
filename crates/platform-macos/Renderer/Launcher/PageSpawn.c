#include "PageWait.h"

PageRun page_launch(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                    uint64_t deadline, int caller, void (^sent)(void)) {
    if (!path || !owns_wait()) return (PageRun){.receipt = Refused};
    __block Measurement sample = {0};
    __block bool pending = false;
    PageRun result = page_exchange(job, bytes, count, deadline, caller, sent,
        ^pid_t(Transfer *transfer, PageEnds ends, char *mode) {
            (void)transfer;
            return start(path, job, ends.input, ends.output, -1, mode, &sample.pid) ? 0 : sample.pid;
        },
        ^int32_t(Transfer *transfer, bool complete) {
            return disposition(&sample, transfer, complete, &pending);
        });
    result.pending = pending;
    return result;
}

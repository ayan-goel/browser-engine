#include "PageIO.h"
#include "Process.h"

enum { Complete = 1, Stopped = 2, Failed = 3, Refused = 4, Unconfirmed = 6 };

static int32_t disposition(Measurement *sample, Transfer *transfer, bool complete) {
    Termination end;
    // A missed deadline forbids publication even when cleanup succeeds.
    // Only a terminal wait for this exact child releases the service.
    if (!reap(sample->pid, transfer, complete, sample, &end)) return Unconfirmed;
    if (!within_budget(sample) || now() >= transfer->deadline) return Failed;
    if (transfer->stopped && end.signalled && WIFSIGNALED(end.status) &&
        WTERMSIG(end.status) == SIGKILL) return Stopped;
    return complete && WIFEXITED(end.status) && WEXITSTATUS(end.status) == 0 &&
           sample->cpu_us > 0 && active(transfer) ? Complete : Failed;
}

PageRun page_launch(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                    uint64_t deadline, int caller, void (^sent)(void)) {
    if (!path) return (PageRun){.receipt = Refused};
    __block Measurement sample = {0};
    return page_exchange(job, bytes, count, deadline, caller, sent,
        ^pid_t(int input, int output, char *mode) {
            return start(path, job, input, output, -1, mode, &sample.pid) ? 0 : sample.pid;
        },
        ^int32_t(Transfer *transfer, bool complete) {
            return disposition(&sample, transfer, complete);
        });
}

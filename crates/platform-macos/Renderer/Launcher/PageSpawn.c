#include "PageIO.h"
#include "Process.h"

enum { Complete = 1, Stopped = 2, Failed = 3, Refused = 4, Unconfirmed = 6 };

static bool owns_wait(void) {
    // INVARIANT: The serial service has no other waiter or SIGCHLD writer.
    // Automatic reaping would let a PID be recycled before a signal.
    struct sigaction action;
    return !sigaction(SIGCHLD, NULL, &action) && action.sa_handler == SIG_DFL &&
           !(action.sa_flags & SA_NOCLDWAIT);
}

static bool valid_time(struct timeval value) {
    // Bound both operands before converting or adding them. Either alone
    // over three CPU seconds already exceeds the per-process limit.
    return value.tv_sec >= 0 && value.tv_sec <= 3 &&
           value.tv_usec >= 0 && value.tv_usec < 1000000;
}

static bool measured(Measurement *sample, const struct rusage *usage) {
    struct timeval user = usage->ru_utime, system = usage->ru_stime;
    if (!valid_time(user) || !valid_time(system)) return false;
    sample->cpu_us = (user.tv_sec + system.tv_sec) * 1000000L + user.tv_usec + system.tv_usec;
    sample->peak_bytes = usage->ru_maxrss;
    return sample->cpu_us > 0 && within_budget(sample);
}

bool page_still_pending(pid_t pid) {
    if (pid <= 0) return false;
    int status;
    pid_t result = wait4(pid, &status, WNOHANG, NULL);
    return result == 0 || (result == -1 && errno == EINTR) ||
           (result == pid && !WIFEXITED(status) && !WIFSIGNALED(status));
}

static int32_t disposition(Measurement *sample, Transfer *transfer, bool complete, bool *pending) {
    bool attempted = false, signalled = false;
    uint64_t cleanup = 0;
    pid_t pid = sample->pid;
    if (pid <= 0) return Unconfirmed;
    for (;;) {
        // A failed exchange gets one cleanup allowance, including EINTR.
        // The original deadline still decides whether any receipt can pass.
        if (!cleanup && (!complete || !active(transfer))) cleanup = now() + 250000000ULL;
        if (cleanup && now() >= cleanup) {
            *pending = true;
            return Unconfirmed;
        }

        int status;
        struct rusage usage = {0};
        pid_t result = wait4(pid, &status, WNOHANG, &usage);
        if (result == pid) {
            if (WIFEXITED(status) || WIFSIGNALED(status)) {
                if (!measured(sample, &usage) || (cleanup && now() >= cleanup)) return Unconfirmed;
                if (now() >= transfer->deadline) return Failed;
                if (transfer->stopped && signalled && WIFSIGNALED(status) &&
                    WTERMSIG(status) == SIGKILL) return Stopped;
                return !cleanup && WIFEXITED(status) && WEXITSTATUS(status) == 0 &&
                       active(transfer) ? Complete : Failed;
            }
        } else if (result == 0) {
            if (cleanup && !attempted) {
                // Only a pending wait authorizes one signal. A racing exit
                // stays unreaped under our exclusive wait ownership.
                if (!owns_wait()) return Unconfirmed;
                attempted = true;
                signalled = kill(pid, SIGKILL) == 0;
            }
        } else if (result != -1 || errno != EINTR) {
            // ECHILD or an unexpected result permanently disarms this PID.
            return Unconfirmed;
        }
        usleep(500);
    }
}

PageRun page_launch(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                    uint64_t deadline, int caller, void (^sent)(void)) {
    if (!path || !owns_wait()) return (PageRun){.receipt = Refused};
    __block Measurement sample = {0};
    __block bool pending = false;
    PageRun result = page_exchange(job, bytes, count, deadline, caller, sent,
        ^pid_t(int input, int output, char *mode) {
            return start(path, job, input, output, -1, mode, &sample.pid) ? 0 : sample.pid;
        },
        ^int32_t(Transfer *transfer, bool complete) {
            return disposition(&sample, transfer, complete, &pending);
        });
    result.pending = pending;
    return result;
}

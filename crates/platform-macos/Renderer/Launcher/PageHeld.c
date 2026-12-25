#include "PageWait.h"
#include <stdatomic.h>
#include <sys/event.h>

// ADR 236. The operating system holds the child, this owner decides, and
// no refusal here ever leads to another launch.
enum { Changed = NOTE_EXEC | NOTE_FORK };

typedef struct {
    int queue;
    uint32_t seen;
} Watch;

#ifdef LAUNCH_COUNTS
static _Atomic uint32_t started, gone, most;

static void count_start(void) {
    uint32_t live = ++started - gone, seen = most;
    while (live > seen && !atomic_compare_exchange_weak(&most, &seen, live)) {}
}

// Only a wait for this child with its own usage counts as gone.
static int32_t count_end(int32_t receipt) {
    if (receipt != Unconfirmed) gone++;
    return receipt;
}

LaunchCounts page_launch_counts(void) { return (LaunchCounts){started, gone, most}; }
#else
static void count_start(void) {}
static int32_t count_end(int32_t receipt) { return receipt; }
#endif

static bool arm(Watch *watch, pid_t pid) {
    // Register after the launch's own exec. An exited child cannot be
    // registered, so its loss is refused here instead of being missed.
    struct kevent change;
    EV_SET(&change, pid, EVFILT_PROC, EV_ADD, (uint32_t)Changed | NOTE_EXIT, 0, NULL);
    watch->queue = kqueue();
    return watch->queue >= 0 && !kevent(watch->queue, &change, 1, NULL, 0, NULL);
}

static uint32_t observe_events(Watch *watch) {
    struct kevent event;
    struct timespec none = {0};
    int count = kevent(watch->queue, NULL, 0, &event, 1, &none);
    if (count == 1 && !(event.flags & EV_ERROR)) watch->seen |= event.fflags;
    // A failed query cannot show that the confirmed image still runs.
    else if (count) watch->seen = UINT32_MAX;
    return watch->seen;
}

static bool silent(int fd) {
    // Look without reading. EOF from an exited child counts as output too.
    struct pollfd reader = {.fd = fd, .events = POLLIN};
    return poll(&reader, 1, 0) == 0;
}

PageRun page_launch_confirmed(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                              uint64_t deadline, int caller, void (^sent)(void),
                              PageConfirm confirm) {
    if (!path || !confirm || !owns_wait()) return (PageRun){.receipt = Refused};
    __block Measurement sample = {.held = true};
    __block Watch watch = {.queue = -1};
    __block bool pending = false, lost = false;
    PageRun result = page_exchange(job, bytes, count, deadline, caller, sent,
        ^pid_t(Transfer *transfer, PageEnds ends, char *mode) {
            if (spawn(path, job, ends.input, ends.output, -1, mode, true, &sample.pid)) return 0;
            count_start();
            // INVARIANT: Watch, confirm, then look for events and output.
            // Anything the child did before this point refuses it.
            bool ok = arm(&watch, sample.pid) && confirm(sample.pid) &&
                      !observe_events(&watch) && silent(ends.reply);
            // A caller that left meanwhile keeps the child held. The
            // ordinary cleanup then stops it without a byte delivered.
            if (ok && !active(transfer)) return sample.pid;
            if (ok && !kill(sample.pid, SIGCONT)) {
                sample.held = false;
                return sample.pid;
            }
            lost = count_end(disposition(&sample, transfer, false, &pending)) == Unconfirmed;
            return -1;
        },
        ^int32_t(Transfer *transfer, bool complete) {
            int32_t receipt = count_end(disposition(&sample, transfer, complete, &pending));
            // An exec or a helper after confirmation cannot be prevented.
            // It retires this service and never publishes a reply.
            return observe_events(&watch) & Changed ? Unconfirmed : receipt;
        });
    if (watch.queue >= 0) close(watch.queue);
    if (lost) result = (PageRun){.receipt = Unconfirmed, .pid = sample.pid};
    result.pending = pending;
    return result;
}

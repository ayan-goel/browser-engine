// Deterministic syscall results cover ownership failures without touching a
// real process. Every simulated PID stays inside these functions.
#include "../../crates/platform-macos/Renderer/Launcher/PageIO.h"
#include <assert.h>
#include <errno.h>
#include <signal.h>
#include <limits.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>

enum Scenario { Lost, Pending, Interrupted, Killed, Clean, Foreign, Missing, Malformed, Excess, Denied };
static enum Scenario scenario;
static int waits, signals;
static uint64_t clock_ns;

static pid_t observe(pid_t pid, int *status, int flags, struct rusage *usage) {
    assert(pid == 42 && flags == WNOHANG);
    waits++;
    if (scenario == Lost || scenario == Interrupted) {
        errno = scenario == Lost ? ECHILD : EINTR;
        return -1;
    }
    if (scenario == Foreign) return 99;
    if (scenario == Pending || scenario == Denied || (scenario == Killed && waits == 1))
        return 0;
    *status = scenario == Killed ? SIGKILL : 0;
    if (!usage) return pid;
    usage->ru_utime.tv_usec = scenario == Missing ? 0 : 1;
    if (scenario == Malformed) usage->ru_utime.tv_usec = 1000000;
    usage->ru_maxrss = (256L << 20) + (scenario == Excess);
    return pid;
}

static int stop_child(pid_t pid, int sig) {
    assert(pid == 42 && sig == SIGKILL && waits == 1 && !signals);
    signals++;
    if (scenario == Denied) {
        errno = EPERM;
        return -1;
    }
    return 0;
}

static int advance(useconds_t delay) {
    assert(delay && waits <= 1000);
    clock_ns += delay * 1000;
    return 0;
}

#define wait4 observe
#define kill stop_child
#define usleep advance
#define now() clock_ns
#include "../../crates/platform-macos/Renderer/Launcher/PageHeld.c"

static void run(enum Scenario trial, int expected, int sent) {
    scenario = trial;
    clock_ns = 1;
    signals = waits = 0;
    Transfer transfer = {.stopped = true, .deadline = 5000000000ULL, .caller = -1};
    Measurement sample = {.pid = 42};
    bool pending = false;
    assert(disposition(&sample, &transfer, false, &pending) == expected);
    assert(pending == (trial == Pending || trial == Interrupted || trial == Denied));
    assert(signals == sent);
    if (trial == Pending || trial == Interrupted || trial == Denied) {
        assert(clock_ns == 250000001);
    } else {
        assert(waits == 1 + sent);
    }
}

int main(void) {
    run(Lost, Unconfirmed, 0);
    run(Foreign, Unconfirmed, 0);
    run(Pending, Unconfirmed, 1);
    run(Interrupted, Unconfirmed, 0);
    run(Denied, Unconfirmed, 1);
    run(Clean, Failed, 0);
    run(Killed, Stopped, 1);
    run(Missing, Unconfirmed, 0);
    run(Malformed, Unconfirmed, 0);
    run(Excess, Unconfirmed, 0);
    scenario = Pending;
    assert(page_still_pending(42));
    scenario = Interrupted;
    assert(page_still_pending(42));
    scenario = Clean;
    assert(!page_still_pending(42));
    scenario = Lost;
    assert(!page_still_pending(42));
    assert(!signals);

    // Pin the three-second boundary independently of real CPU scheduling.
    struct rusage usage = {.ru_maxrss = 1, .ru_utime.tv_sec = 2, .ru_stime.tv_sec = 1};
    Measurement sample = {0};
    assert(measured(&sample, &usage) && sample.cpu_us == 3000000);
    usage.ru_stime.tv_usec = 1;
    assert(!measured(&sample, &usage));
    usage.ru_stime.tv_usec = -1;
    assert(!measured(&sample, &usage));
    usage.ru_stime.tv_sec = LONG_MAX;
    usage.ru_stime.tv_usec = 0;
    assert(!measured(&sample, &usage));
    // Killed while paused, a child may never have been charged any time.
    // That excuses only a missing CPU reading, never a missing peak.
    usage = (struct rusage){.ru_maxrss = 1};
    assert(!measured(&sample, &usage));
    sample.held = true;
    assert(measured(&sample, &usage));
    usage.ru_maxrss = 0;
    assert(!measured(&sample, &usage));
    puts("Verified wait ownership, one forced stop, usage and bounded retirement");
}

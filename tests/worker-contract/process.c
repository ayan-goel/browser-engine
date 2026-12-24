#include "owner.h"
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdlib.h>
#include <sys/event.h>
#include <sys/wait.h>

static bool spawn(const char *path, char mode, bool held, const int ends[2], pid_t *pid) {
    posix_spawnattr_t attrs;
    posix_spawn_file_actions_t actions;
    if (posix_spawnattr_init(&attrs)) return false;
    if (posix_spawn_file_actions_init(&actions)) {
        posix_spawnattr_destroy(&attrs);
        return false;
    }
    // Only three descriptors survive. No page, lease or path is passed,
    // because the image is still unconfirmed at this point.
    sigset_t empty;
    sigemptyset(&empty);
    short flags = POSIX_SPAWN_CLOEXEC_DEFAULT | POSIX_SPAWN_SETSIGMASK;
    if (held) flags |= POSIX_SPAWN_START_SUSPENDED;
    char option[] = {mode, 0};
    char *args[] = {"Worker", option, NULL}, *environment[] = {NULL};
    bool ok = !posix_spawnattr_setflags(&attrs, flags) &&
              !posix_spawnattr_setsigmask(&attrs, &empty) &&
              !posix_spawn_file_actions_adddup2(&actions, ends[0], STDIN_FILENO) &&
              !posix_spawn_file_actions_adddup2(&actions, ends[1], STDOUT_FILENO) &&
              !posix_spawn_file_actions_addopen(&actions, STDERR_FILENO, "/dev/null", O_WRONLY, 0) &&
              !posix_spawn(pid, path, &actions, &attrs, args, environment);
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attrs);
    return ok && *pid > 0;
}

bool start(Worker *worker, const char *path, char mode, bool held) {
    int input[2], output[2];
    if (pipe(input)) return false;
    if (pipe(output)) {
        close(input[0]);
        close(input[1]);
        return false;
    }
    *worker = (Worker){ .input = input[1], .output = output[0], .watch = kqueue() };
    int ends[] = {input[0], output[1]};
    bool ok = worker->watch >= 0 && !fcntl(input[1], F_SETFL, O_NONBLOCK) &&
              !fcntl(output[0], F_SETFL, O_NONBLOCK) &&
              spawn(path, mode, held, ends, &worker->pid);
    close(input[0]);
    close(output[1]);
    if (!ok) {
        discard(worker);
        return false;
    }
    if (!held) return true;
    // Register while the child is held, after the launch's own exec. Any
    // event from here on means a different image, a helper or an exit.
    struct kevent event;
    EV_SET(&event, worker->pid, EVFILT_PROC, EV_ADD, NOTE_EXEC | NOTE_FORK | NOTE_EXIT, 0, NULL);
    if (!kevent(worker->watch, &event, 1, NULL, 0, NULL)) return true;
    force(worker);
    discard(worker);
    return false;
}

bool changed(Worker *worker) {
    struct kevent event;
    struct timespec poll = {0};
    int count = kevent(worker->watch, NULL, 0, &event, 1, &poll);
    // A failed query cannot show that the confirmed image still runs.
    if (count) worker->changed = true;
    return worker->changed;
}

bool silent(const Worker *worker) {
    // Look without reading. The refused case still reports which image
    // spoke, and EOF from an exited child must count as output too.
    struct pollfd event = { .fd = worker->output, .events = POLLIN };
    return poll(&event, 1, 0) == 0;
}

bool resume(Worker *worker) {
    return worker->pid > 0 && !kill(worker->pid, SIGCONT);
}

static void measure(Worker *worker, const struct rusage *usage) {
    struct timeval u = usage->ru_utime, s = usage->ru_stime;
    worker->cpu = (u.tv_sec + s.tv_sec) * 1000000L + u.tv_usec + s.tv_usec;
    worker->peak = usage->ru_maxrss;
    // Reuse the S03 worker ceilings. A reading outside them ends admission.
    worker->measured = worker->cpu > 0 && worker->cpu <= 3000000 && worker->peak > 0 &&
                       worker->peak <= 256L << 20;
}

bool ended(Worker *worker, uint64_t until) {
    while (worker->pid > 0) {
        struct rusage usage = {0};
        pid_t result = wait4(worker->pid, &worker->status, WNOHANG, &usage);
        if (result == worker->pid && (WIFEXITED(worker->status) || WIFSIGNALED(worker->status))) {
            // INVARIANT: This wait frees the number for reuse. Disarm it
            // in the same step so nothing can signal a later process.
            worker->pid = 0;
            measure(worker, &usage);
            return true;
        }
        if (result > 0 || (result < 0 && errno != EINTR)) {
            worker->pid = 0;
            return false;
        }
        if (now() >= until) return false;
        usleep(200);
    }
    return false;
}

bool force(Worker *worker) {
    if (ended(worker, 0)) return true;
    // The wait above just returned pending and nobody else can reap, so
    // the number still names this child even if it exits right now.
    return worker->pid > 0 && !kill(worker->pid, SIGKILL) && ended(worker, now() + 250 * ms);
}

void discard(Worker *worker) {
    if (worker->input >= 0) close(worker->input);
    if (worker->output >= 0) close(worker->output);
    if (worker->watch >= 0) close(worker->watch);
    worker->input = worker->output = worker->watch = -1;
}

Operation issue(void) {
    static uint64_t next;
    Operation op = { .ticket = { .operation = ++next, .until = now() + 5000 * ms } };
    arc4random_buf(op.ticket.nonce, sizeof op.ticket.nonce);
    return op;
}

bool contract(Worker *worker, Operation *op, const char *rule) {
    // Check output last. A child resumed by someone else may have run,
    // and even a matching image then loses this operation.
    Observation seen = { .identity = check_running(worker->pid, rule) == 0 };
    seen.changed = changed(worker);
    seen.spoke = !silent(worker);
    return confirm(op, seen, now()) && resume(worker);
}

bool deliver(Worker *worker, Operation *op, uint32_t *sum, bool lease) {
    Request request;
    if (!release(op, changed(worker), lease, now())) return false;
    request.ticket = op->ticket;
    arc4random_buf(request.page, sizeof request.page);
    *sum = checksum(request.page);
    return write(worker->input, &request, sizeof request) == sizeof request;
}

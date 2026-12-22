#pragma once
#include "Child.h"
#include "Transfer.h"
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static int start(const char *path, RenderJob job, int input, int output, int progress, char *mode, pid_t *pid) {
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attributes;
    int error = posix_spawnattr_init(&attributes);
    if (error) return error;
    error = posix_spawn_file_actions_init(&actions);
    if (error) {
        posix_spawnattr_destroy(&attributes);
        return error;
    }

    // INVARIANT: No launcher descriptors, environment or XPC channel go to
    // the tool. Only the paint control gets a third private pipe on stderr.
    char tab[21], document[21], request[21];
    snprintf(tab, sizeof tab, "%" PRIu64, job.tab);
    snprintf(document, sizeof document, "%" PRIu64, job.document);
    snprintf(request, sizeof request, "%" PRIu64, job.request);
    char *args[] = {"Raster", tab, document, request, mode, NULL};
    char *environment[] = {NULL};
    error = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_CLOEXEC_DEFAULT);
    if (!error) error = posix_spawn_file_actions_adddup2(&actions, input, STDIN_FILENO);
    if (!error) error = posix_spawn_file_actions_adddup2(&actions, output, STDOUT_FILENO);
    if (!error) {
        error = progress < 0
            ? posix_spawn_file_actions_addopen(&actions, STDERR_FILENO, "/dev/null", O_WRONLY, 0)
            : posix_spawn_file_actions_adddup2(&actions, progress, STDERR_FILENO);
    }
    if (!error) error = posix_spawn_file_actions_addchdir_np(&actions, "/");
    if (!error) error = posix_spawn(pid, path, &actions, &attributes, args, environment);
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attributes);
    return error;
}

static bool send_packet(int fd, const uint8_t *data, size_t length, Transfer *transfer) {
    // A request can exceed the kernel pipe buffer. Nonblocking writes keep
    // a slow or exited reader inside the same deadline as output and reap.
    int flags = fcntl(fd, F_GETFL);
    if (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0 ||
        fcntl(fd, F_SETNOSIGPIPE, 1) < 0) return false;
    struct pollfd writer = {.fd = fd, .events = POLLOUT};
    size_t sent = 0;
    while (sent < length && active(transfer)) {
        int ready = poll(&writer, 1, 5);
        if (ready < 0 && errno == EINTR) continue;
        if (ready == 0) continue;
        if (ready < 0 || !(writer.revents & POLLOUT)) return false;
        ssize_t n = write(fd, data + sent, length - sent);
        if (n < 0 && (errno == EINTR || errno == EAGAIN)) continue;
        if (n <= 0) return false;
        sent += (size_t)n;
    }
    return sent == length;
}

typedef struct {
    int status;
    bool signalled;
} Termination;

static bool reap(pid_t pid, Transfer *transfer, bool complete, Measurement *sample,
                 Termination *termination) {
    // Only this thread owns the unreaped spawn. Cleanup on a failed
    // transfer or timeout may also need SIGKILL but can never pass a stop.
    if (pid <= 0) return false;
    int status;
    struct rusage usage = {0};
    pid_t result;
    bool signalled = false;
    for (;;) {
        if (!complete || !active(transfer)) {
            signalled = kill(pid, SIGKILL) == 0;
            if (!signalled && errno != ESRCH) return false;
            do {
                result = wait4(pid, &status, 0, &usage);
            } while (result < 0 && errno == EINTR);
            break;
        }
        result = wait4(pid, &status, WNOHANG, &usage);
        if (result == pid) break;
        if (result < 0 && errno != EINTR) return false;
        usleep(500);
    }
    if (result != pid || !(WIFEXITED(status) || WIFSIGNALED(status))) return false;
    sample->peak_bytes = usage.ru_maxrss;
    sample->cpu_us = (usage.ru_utime.tv_sec + usage.ru_stime.tv_sec) * 1000000L +
                     usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    *termination = (Termination){.status = status, .signalled = signalled};
    return true;
}

static bool within_budget(const Measurement *sample) {
    return sample->peak_bytes > 0 && sample->peak_bytes <= (256L << 20) &&
           sample->cpu_us >= 0 && sample->cpu_us <= 3000000L;
}

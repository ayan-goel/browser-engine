#include "Child.h"
#include "Receive.h"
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

static int start(const char *path, RenderJob job, int input, int output, int progress, pid_t *pid) {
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
    char *mode = job.mode == 2 ? "--raster" : job.mode == 3 ? "--sheets" : "--images";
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

static bool finish(pid_t pid, Transfer *transfer, bool complete, StopPoint stop,
                   Measurement *sample) {
    // Only this thread owns the unreaped spawn. Cleanup on a failed
    // transfer or timeout may also need SIGKILL but can never pass a stop.
    if (pid <= 0) return false;
    int status;
    struct rusage usage = {0};
    pid_t result;
    bool signalled = false;
    for (;;) {
        if (!complete || stop == StopBeforeInput || stop == StopDuringPaint || !active(transfer)) {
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
    if (result != pid || now() >= transfer->deadline) return false;
    sample->peak_bytes = usage.ru_maxrss;
    sample->cpu_us = (usage.ru_utime.tv_sec + usage.ru_stime.tv_sec) * 1000000L +
                     usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // Only this owner's confirmed kill and matching wait status can
    // acknowledge a client cancellation. A timeout is never a stop.
    if (transfer->stopped) {
        sample->cancelled = signalled && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL &&
                            sample->peak_bytes > 0 && sample->peak_bytes <= (256L << 20) &&
                            sample->cpu_us >= 0 && sample->cpu_us <= 3000000L;
        return false;
    }
    if (!complete) return false;
    // A pre-input stop may precede the first CPU charge. Require real
    // usage for the painting child and retain the normal frame peak check.
    if (stop != StopBeforeInput && (sample->peak_bytes <= 0 || sample->peak_bytes > (256L << 20)))
        return false;
    if (stop == RunNormally)
        return WIFEXITED(status) && WEXITSTATUS(status) == 0 &&
               sample->cpu_us > 0 && sample->cpu_us <= 3000000L;
    if (stop != StopBeforeInput && (sample->cpu_us <= 0 || sample->cpu_us > 3000000L)) return false;
    // Only a voluntary exit after the fixed raster and access checks proves
    // loss before delivery. Neither timeout cleanup nor a crash qualifies.
    if (stop == ExpectEarlyExit) return WIFEXITED(status) && WEXITSTATUS(status) == 73;
    return signalled && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL;
}

#ifdef PACKAGED_RENDERER
Measurement render_once(const char *path, RenderJob job, uint64_t deadline, int caller,
                        void (^sent)(void),
                        const void *request, size_t length, void *output, size_t expected) {
    const StopPoint stop = RunNormally;
    const uint64_t begin = now();
    if (caller < 3 || !sent || deadline <= begin || deadline - begin > 5000000000ULL)
        return (Measurement){0};
    // The sealed package has no stop fixtures, progress pipe or early-exit
    // controls. Only validated scan and raster jobs can reach its tool.
    if (!job.tab || !job.document || !job.request || job.mode < 2 || job.mode > 4 ||
        !request || !output || expected < 32 || expected > (16U << 20) + (64U << 10) + 36)
        return (Measurement){0};
#else
Measurement run_child(const char *path, RenderJob job, StopPoint stop,
                      const void *request, size_t length, void *output, size_t expected) {
    const int caller = -1;
    const uint64_t begin = now(), deadline = begin + 5000000000ULL;
#endif
    Measurement failure = {0}, sample = {0};
    int input[2], output_pipe[2], progress[2] = {-1, -1};
    Transfer transfer = {.deadline = deadline, .caller = caller};
    if (!active(&transfer)) return failure;
    // INVARIANT: Reject before opening pipes or launching a process.
    // The v2 payload budget excludes its fixed operation header.
    if (length < 32 || length > (1U << 20) + 32) {
        failure.spawn_error = EMSGSIZE;
        return failure;
    }
    if (pipe(input) != 0) return failure;
    if (pipe(output_pipe) != 0) {
        close(input[0]);
        close(input[1]);
        return failure;
    }
    if (stop == StopDuringPaint && pipe(progress) != 0) {
        close(input[0]);
        close(input[1]);
        close(output_pipe[0]);
        close(output_pipe[1]);
        return failure;
    }
    uint64_t before = now();
    int error = start(path, job, input[0], output_pipe[1], progress[1], &sample.pid);
    sample.spawn_ns = now() - before;
    if (error) failure.spawn_error = error;
    close(input[0]);
    close(output_pipe[1]);
    if (stop == StopDuringPaint) close(progress[1]);

    // Keep stdin open only for the pre-input stop. The paint control
    // requires the full packet and EOF before the guest can make progress.
    bool complete = !error;
    if (stop != StopBeforeInput) {
        complete = complete && send_packet(input[1], request, length, &transfer);
        close(input[1]);
#ifdef PACKAGED_RENDERER
        if (complete && job.mode == 2) sent();
#endif
        if (stop == StopDuringPaint)
            complete = complete && checkpoint(progress[0], deadline);
        else if (stop == ExpectEarlyExit)
            complete = complete && collect(output_pipe[0], NULL, 0, deadline, true);
        else
            complete = complete && collect_active(output_pipe[0], output, expected, &transfer, true);
    }
    bool valid = !error && finish(sample.pid, &transfer, complete, stop, &sample);
    if (stop == StopBeforeInput) close(input[1]);
    if (stop == StopDuringPaint) {
        valid = valid && collect(progress[0], NULL, 0, deadline, true) &&
                collect(output_pipe[0], NULL, 0, deadline, true);
        close(progress[0]);
    }
    close(output_pipe[0]);
    sample.child_ns = now() - begin;
    if (sample.cancelled && now() < deadline) return sample;
    return valid && now() < deadline && active(&transfer) ? sample : failure;
}

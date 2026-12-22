#include "Child.h"
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <limits.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC); }

static int start(const char *path, uint64_t operation, int input, int output, pid_t *pid) {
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
    // the tool. Only the two private pipes and a discarded stderr are needed.
    char id[21];
    snprintf(id, sizeof id, "%" PRIu64, operation);
    char *args[] = {"Raster", id, NULL};
    char *environment[] = {NULL};
    error = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_CLOEXEC_DEFAULT);
    if (!error) error = posix_spawn_file_actions_adddup2(&actions, input, STDIN_FILENO);
    if (!error) error = posix_spawn_file_actions_adddup2(&actions, output, STDOUT_FILENO);
    if (!error) error = posix_spawn_file_actions_addopen(&actions, STDERR_FILENO, "/dev/null", O_WRONLY, 0);
    if (!error) error = posix_spawn(pid, path, &actions, &attributes, args, environment);
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attributes);
    return error;
}

static bool collect(int fd, uint8_t *output, size_t expected, uint64_t deadline) {
    size_t used = 0;
    struct pollfd reader = {.fd = fd, .events = POLLIN};
    while (now() < deadline) {
        // Require EOF after the exact frame, even across separate writes.
        int ready = poll(&reader, 1, 5);
        if (ready < 0 && errno != EINTR) return false;
        if (ready <= 0) continue;
        uint8_t extra;
        ssize_t count = used == expected ? read(fd, &extra, 1)
                                         : read(fd, output + used, expected - used);
        if (count == 0) return used == expected;
        if (count < 0 || used == expected) return false;
        used += (size_t)count;
    }
    return false;
}

static bool finish(pid_t pid, uint64_t deadline, bool complete, bool cancel) {
    int status;
    // Only this thread may reap the child. Never signal a PID after
    // reaping it or losing ownership.
    while (complete && now() < deadline) {
        struct rusage usage = {0};
        pid_t result = wait4(pid, &status, WNOHANG, &usage);
        if (result == pid) {
            // Darwin reports peak RSS in bytes. Check it independently of
            // live sampling in the child before accepting any output.
            return WIFEXITED(status) && WEXITSTATUS(status) == 0 &&
                   usage.ru_maxrss > 0 && usage.ru_maxrss <= (256L << 20);
        }
        if (result < 0 && errno != EINTR) return false;
        usleep(500);
    }
    if (kill(pid, SIGKILL) != 0 && errno != ESRCH) return false;
    pid_t result;
    do {
        result = waitpid(pid, &status, 0);
    } while (result < 0 && errno == EINTR);
    return cancel && result == pid && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL;
}

Measurement run_child(const char *path, uint64_t operation, bool cancel,
                      const void *request, size_t length, void *output, size_t expected) {
    Measurement failure = {0}, sample = {0};
    int input[2], output_pipe[2];
    uint64_t begin = now(), deadline = begin + 5000000000ULL;
    // The fixed request fits atomically in a new empty pipe. The parent
    // never waits on a write while the child is blocked on its output.
    if (length > PIPE_BUF || pipe(input) != 0) return failure;
    if (pipe(output_pipe) != 0) {
        close(input[0]);
        close(input[1]);
        return failure;
    }
    uint64_t before = now();
    int error = start(path, operation, input[0], output_pipe[1], &sample.pid);
    sample.spawn_ns = now() - before;
    if (error) failure.spawn_error = error;
    close(input[0]);
    close(output_pipe[1]);
    // A failed exec can close the read end early. Turn EPIPE into an
    // ordinary failed operation so the launcher can still reap the child.
    bool complete = !error && !cancel && fcntl(input[1], F_SETNOSIGPIPE, 1) == 0 &&
                    now() < deadline &&
                    write(input[1], request, length) == (ssize_t)length;
    if (!cancel) close(input[1]);
    complete = complete && collect(output_pipe[0], output, expected, deadline);
    close(output_pipe[0]);
    // In the cancellation control hold stdin open until SIGKILL so an
    // ordinary EOF failure cannot be mistaken for successful cancellation.
    bool valid = !error && finish(sample.pid, deadline, complete, cancel);
    if (cancel) close(input[1]);
    sample.child_ns = now() - begin;
    return valid && sample.child_ns < 5000000000ULL ? sample : failure;
}

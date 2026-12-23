#include "launch.h"
#include <Security/Security.h>
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdbool.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

typedef struct {
    const char *name, *path, *role, *hash;
    char marker;
    char command;
} Trial;

typedef struct {
    pid_t pid;
    int status;
    struct rusage usage;
} Child;

static const uint64_t ms = 1000000;
static uint64_t now(void) {
    return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
}

static bool send_signal(Child *child, int number) {
    // INVARIANT: Only this thread waits. No PID is accepted from outside
    // spawn or used for a signal once wait4 has consumed terminal status.
    return child->pid > 0 && kill(child->pid, number) == 0;
}

typedef enum { FAILED, TERMINAL, PENDING } Wait;

static Wait observe(Child *child, uint64_t until) {
    while (child->pid > 0) {
        // The final nonblocking check must start at or after the cutoff
        // to count as pending throughout the grace period.
        uint64_t before = now();
        pid_t result = wait4(child->pid, &child->status, WNOHANG, &child->usage);
        if (result == child->pid) {
            if (!WIFEXITED(child->status) && !WIFSIGNALED(child->status)) return FAILED;
            child->pid = 0;
            return TERMINAL;
        }
        if (result < 0 && errno != EINTR) {
            // Lost ownership cannot justify another signal, even on failure.
            if (errno == ECHILD) child->pid = 0;
            return FAILED;
        }
        if (before >= until) return result == 0 ? PENDING : FAILED;
        usleep(1000);
    }
    return FAILED;
}

static bool read_byte(int fd, char *byte, uint64_t deadline) {
    while (now() < deadline) {
        ssize_t n = read(fd, byte, 1);
        if (n == 1) return true;
        if (n == 0 || (errno != EAGAIN && errno != EINTR)) return false;
        usleep(1000);
    }
    return false;
}

static bool stop(Child *child, char command, uint64_t deadline, uint64_t *grace) {
    if (!send_signal(child, SIGTERM)) return false;
    uint64_t start = now();
    uint64_t end = start + 250 * ms;
    if (end > deadline) return false;
    Wait result = observe(child, end);
    uint64_t finished = now();
    *grace = (finished - start) / ms;
    if (command == 'T') return result == TERMINAL && finished <= end;

    // A pending wait at the grace boundary permits escalation. A late
    // normal exit can never count as a forced stop.
    return result == PENDING && send_signal(child, SIGKILL);
}

static bool exchange(Trial trial, Child *child, int input, int output, uint64_t deadline) {
    int32_t validation = check_guest(child->pid, trial.role, trial.hash);
    char bytes[3] = "-";
    char extra;
    uint64_t grace = 0;
    // No buffered marker or EOF is allowed before our decision. This
    // observation cannot exclude a third-party resume after the check.
    if (read(output, &extra, 1) != -1 || errno != EAGAIN || now() >= deadline) return false;
    if (!trial.command) {
        if (validation != errSecCSReqFailed) {
            fprintf(stderr, "expected pin rejection, got %d\n", (int)validation);
            return false;
        }
        if (!send_signal(child, SIGKILL)) return false;
    } else {
        if (validation != errSecSuccess) {
            fprintf(stderr, "dynamic check failed: %d\n", (int)validation);
            return false;
        }
        if (!send_signal(child, SIGCONT) || !read_byte(output, bytes, deadline) ||
            bytes[0] != trial.marker || now() >= deadline ||
            write(input, &trial.command, 1) != 1 ||
            !read_byte(output, bytes + 1, deadline) || bytes[1] != 'R') return false;
        if (trial.command != 'H' && !stop(child, trial.command, deadline, &grace)) return false;
    }
    if (child->pid && observe(child, deadline) != TERMINAL) return false;
    if (read(output, &extra, 1) != 0 || now() >= deadline) return false;
    struct rusage usage = child->usage;
    long cpu = (usage.ru_utime.tv_sec + usage.ru_stime.tv_sec) * 1000000L +
               usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    bool exited = WIFEXITED(child->status);
    // Refuse the next trial on an unexpected disposition even before
    // the independent transcript check sees the complete set.
    int expected = trial.command == 'T' ? SIGTERM : SIGKILL;
    if (trial.command == 'H') {
        if (!exited || WEXITSTATUS(child->status) != 0) return false;
    } else if (exited || WTERMSIG(child->status) != expected) {
        return false;
    }
    printf("%s %d %s %s %d %llu %ld %ld\n", trial.name, (int)validation, bytes,
           exited ? "exit" : "signal", exited ? WEXITSTATUS(child->status) : WTERMSIG(child->status),
           grace, cpu, usage.ru_maxrss);
    return true;
}

static bool run(Trial trial) {
    uint64_t deadline = now() + 5000 * ms;
    int input[2], output[2];
    if (pipe(input) || pipe(output) || fcntl(output[0], F_SETFL, O_NONBLOCK) < 0 ||
        fcntl(input[1], F_SETFL, O_NONBLOCK) < 0) return false;
    Child child = {0};
    int error = spawn_suspended(trial.path, input[0], output[1], &child.pid);
    close(input[0]);
    close(output[1]);
    if (error || child.pid <= 0) {
        fprintf(stderr, "spawn failed: %d\n", error);
        return false;
    }
    bool ok = exchange(trial, &child, input[1], output[0], deadline);
    close(input[1]);
    close(output[0]);
    // The extra second is for failed-test cleanup only. Never issue a
    // receipt or run another trial if the original budget expired.
    if (child.pid > 0) {
        bool sent = send_signal(&child, SIGKILL);
        Wait result = observe(&child, now() + 1000 * ms);
        fprintf(stderr, "cleanup sent=%d terminal=%d status=%d\n",
                sent, result == TERMINAL, child.status);
        return false;
    }
    return ok;
}

int main(void) {
    // Clear SA_NOCLDWAIT before any spawn. Automatic reaping would break
    // the lifetime guarantee on which all numeric signals here depend.
    struct sigaction action = {.sa_handler = SIG_DFL};
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGCHLD, &action, NULL) || signal(SIGPIPE, SIG_IGN) == SIG_ERR) return 1;
    const Trial trials[] = {
        {"hello-a", TOOLS "A", ROLE, PIN_A, 'A', 'H'},
        {"hello-b", TOOLS "B", ROLE, PIN_B, 'B', 'H'},
        {"changed-hash", TOOLS "B", ROLE, PIN_A, 'B', 0},
        {"wrong-id", TOOLS "A", ROLE ".other", PIN_A, 'A', 0},
        {"cooperative", TOOLS "A", ROLE, PIN_A, 'A', 'T'},
        {"resistant", TOOLS "A", ROLE, PIN_A, 'A', 'I'},
    };
    for (size_t i = 0; i < sizeof trials / sizeof trials[0]; ++i) {
        if (!run(trials[i])) {
            fprintf(stderr, "%s failed\n", trials[i].name);
            return 1;
        }
    }
    return 0;
}

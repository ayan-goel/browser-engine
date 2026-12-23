#include "study.h"
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

typedef struct {
    pid_t pid;
    int status;
    struct rusage usage;
} Worker;

typedef enum { FAILED, PENDING, TERMINAL } Observation;

static const uint64_t ms = 1000000;

static uint64_t now(void) {
    return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
}

static Observation observe(Worker *worker, uint64_t end) {
    while (worker->pid > 0) {
        uint64_t before = now();
        pid_t result = wait4(worker->pid, &worker->status, WNOHANG, &worker->usage);
        if (result == worker->pid && (WIFEXITED(worker->status) || WIFSIGNALED(worker->status))) {
            worker->pid = 0;
            return TERMINAL;
        }
        if (result != 0 && !(result < 0 && errno == EINTR)) {
            // Fail closed on a lost wait right or any unexpected observation.
            // Retrying a signal with this number could reach a different task.
            worker->pid = 0;
            return FAILED;
        }
        // Only a zero from a check begun at or after the cutoff proves the
        // child remained pending. EINTR at that boundary fails this check.
        if (before >= end) return result == 0 ? PENDING : FAILED;
        usleep(1000);
    }
    return FAILED;
}

static bool request(Worker *worker, int number) {
    // INVARIANT: Only this owner waits. Even a racing exit retains the
    // child's PID until reap. Only an actual pending wait permits a signal.
    return observe(worker, now()) == PENDING && kill(worker->pid, number) == 0;
}

static bool stop(Worker *worker, uint64_t deadline, uint64_t *elapsed) {
    if (!request(worker, SIGTERM)) return false;
    uint64_t start = now();
    uint64_t end = start + 250 * ms;
    if (end >= deadline) return false;
    Observation result = observe(worker, end);
    uint64_t finished = now();
    *elapsed = (finished - start) / ms;
    if (result == TERMINAL) {
        return finished <= end && WIFSIGNALED(worker->status) &&
               WTERMSIG(worker->status) == SIGTERM;
    }
    // An interrupted wait or a racing clean exit cannot authorize escalation.
    return result == PENDING && request(worker, SIGKILL) &&
           observe(worker, deadline) == TERMINAL && WIFSIGNALED(worker->status) &&
           WTERMSIG(worker->status) == SIGKILL;
}

static bool expect(int fd, int expected, uint64_t deadline) {
    while (now() < deadline) {
        unsigned char row;
        ssize_t count = read(fd, &row, 1);
        if (count == 0) return expected == EOF;
        if (count == 1) return row == expected;
        if (errno != EAGAIN && errno != EINTR) return false;
        usleep(1000);
    }
    return false;
}

static bool collect(Worker *worker, Mode mode, int reader, uint64_t deadline) {
    int rows = mode == FULL ? 8 : 4;
    for (int index = 0; index < rows; ++index) {
        if (!expect(reader, index % 2 ? 0x55 : 0xaa, deadline)) return false;
    }

    uint64_t elapsed = 0;
    if (mode == FULL) {
        if (observe(worker, deadline) != TERMINAL || !WIFEXITED(worker->status) ||
            WEXITSTATUS(worker->status) != 0) return false;
    } else {
        // Require a live, empty lease before announcing progress. An
        // already-closed pipe would give false evidence of active Stop.
        char extra;
        if (read(STDIN_FILENO, &extra, 1) != -1 || errno != EAGAIN ||
            write(STDOUT_FILENO, "R", 1) != 1 || !expect(STDIN_FILENO, EOF, deadline) ||
            !stop(worker, deadline, &elapsed)) return false;
        if (WTERMSIG(worker->status) != (mode == STOP ? SIGTERM : SIGKILL)) return false;
    }
    if (!expect(reader, EOF, deadline) || now() >= deadline) return false;

    struct timeval user = worker->usage.ru_utime;
    struct timeval system = worker->usage.ru_stime;
    long peak = worker->usage.ru_maxrss;
    // Bound seconds before conversion. Refuse a missing or out-of-budget
    // terminal sample even after a successful forced stop.
    if (user.tv_sec < 0 || user.tv_sec > 3 || system.tv_sec < 0 || system.tv_sec > 3 ||
        user.tv_usec < 0 || user.tv_usec >= 1000000 ||
        system.tv_usec < 0 || system.tv_usec >= 1000000) return false;
    long cpu = (user.tv_sec + system.tv_sec) * 1000000L + user.tv_usec + system.tv_usec;
    if (cpu <= 0 || cpu > 3000000 || peak <= 0 || peak > (256L << 20)) return false;
    bool exited = WIFEXITED(worker->status);
    return dprintf(STDOUT_FILENO, "%d %s %d %llu %ld %ld\n", rows, exited ? "exit" : "signal",
                   exited ? WEXITSTATUS(worker->status) : WTERMSIG(worker->status),
                   elapsed, cpu, peak) > 0;
}

int main(int argc, char **argv) {
    uint64_t deadline = now() + 5000 * ms;
    Mode mode;
    if (argc != 2) return 1;
    if (!strcmp(argv[1], "full")) mode = FULL;
    else if (!strcmp(argv[1], "stop")) mode = STOP;
    else if (!strcmp(argv[1], "resistant")) mode = RESISTANT;
    else return 1;

    // Restore ordinary zombie retention before fork. Unblock the timer
    // and termination signals so a blocked SIGTERM cannot fake resistance.
    struct sigaction action = {.sa_handler = SIG_DFL};
    sigset_t empty;
    int tile[2];
    if (sigemptyset(&action.sa_mask) || sigaction(SIGCHLD, &action, NULL) ||
        sigaction(SIGALRM, &action, NULL) || sigemptyset(&empty) ||
        sigprocmask(SIG_SETMASK, &empty, NULL) || signal(SIGPIPE, SIG_IGN) == SIG_ERR ||
        fcntl(STDIN_FILENO, F_SETFL, O_NONBLOCK) < 0 ||
        fcntl(STDOUT_FILENO, F_SETFL, O_NONBLOCK) < 0 ||
        pipe(tile) || fcntl(tile[0], F_SETFL, O_NONBLOCK) < 0) return 1;

    Worker worker = {0};
    pid_t pid = fork();
    if (pid == 0) draw_tile(mode, tile[0], tile[1]);
    if (pid < 0) return 1;
    worker.pid = pid;
    bool ok = close(tile[1]) == 0 && collect(&worker, mode, tile[0], deadline);
    close(tile[0]);
    if (worker.pid > 0) {
        // Extra time is for cleanup only. No failed trial yields a receipt.
        request(&worker, SIGKILL);
        observe(&worker, now() + 1000 * ms);
        return 1;
    }
    return ok ? 0 : 1;
}

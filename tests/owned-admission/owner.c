#include "owner.h"
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>

static bool launch(Child *child) {
    int control[2], output[2], page[2];
    if (pipe(control) || pipe(output) || pipe(page) ||
        control[0] < PAGE || !nonblocking(control[1]) ||
        !nonblocking(output[0]) || !nonblocking(page[1])) return false;
    posix_spawnattr_t attrs;
    posix_spawn_file_actions_t actions;
    if (posix_spawnattr_init(&attrs) || posix_spawn_file_actions_init(&actions)) return false;

    // Copy stdin before replacing fd 3, which may be its original read
    // end. Close-by-default excludes every unlisted parent descriptor.
    sigset_t empty;
    sigemptyset(&empty);
    char *args[] = {"AdmissionFixture", NULL};
    char *environment[] = {NULL};
    pid_t pid = 0;
    bool spawned = !posix_spawnattr_setflags(&attrs, POSIX_SPAWN_CLOEXEC_DEFAULT |
                                                     POSIX_SPAWN_SETSIGMASK) &&
                   !posix_spawnattr_setsigmask(&attrs, &empty) &&
                   !posix_spawn_file_actions_adddup2(&actions, control[0], STDIN_FILENO) &&
                   !posix_spawn_file_actions_adddup2(&actions, output[1], STDOUT_FILENO) &&
                   !posix_spawn_file_actions_addopen(&actions, STDERR_FILENO, "/dev/null",
                                                     O_WRONLY, 0) &&
                   !posix_spawn_file_actions_adddup2(&actions, page[0], PAGE) &&
                   !posix_spawn(&pid, TOOL, &actions, &attrs, args, environment);
    posix_spawnattr_destroy(&attrs);
    posix_spawn_file_actions_destroy(&actions);
    close(control[0]);
    close(output[1]);
    close(page[0]);
    if (!spawned || pid <= 0) return false;
    child->pid = pid;
    child->control = control[1];
    child->output = output[0];
    child->page = page[1];
    return true;
}

static bool reap(Child *child, uint64_t until, int *status, struct rusage *usage) {
    while (child->pid > 0) {
        pid_t result = wait4(child->pid, status, WNOHANG, usage);
        if (result == child->pid && (WIFEXITED(*status) || WIFSIGNALED(*status))) {
            child->pid = 0;
            return true;
        }
        if ((result < 0 && errno != EINTR) || (result > 0 && result != child->pid)) {
            // Uncertain ownership disarms every further wait and signal.
            child->pid = 0;
            return false;
        }
        if (now() >= until) return false;
        usleep(1000);
    }
    return false;
}

static bool account(struct rusage usage, long *cpu) {
    // Validate components before arithmetic. These final observations
    // enforce the fixture ceilings only after this child's own wait.
    struct timeval u = usage.ru_utime, s = usage.ru_stime;
    if (u.tv_sec < 0 || s.tv_sec < 0 || u.tv_sec > 3 || s.tv_sec > 3 ||
        u.tv_usec < 0 || s.tv_usec < 0 || u.tv_usec >= 1000000 || s.tv_usec >= 1000000)
        return false;
    *cpu = (u.tv_sec + s.tv_sec) * 1000000L + u.tv_usec + s.tv_usec;
    return *cpu > 0 && *cpu <= 3000000 && usage.ru_maxrss > 0 &&
           usage.ru_maxrss <= 256 * 1024 * 1024;
}

static bool run(Trial trial, const char *name) {
    Child child = { .deadline = now() + 5000 * ms };
    if (!launch(&child)) return false;
    bool matched = exchange(&child, trial);
    if (child.control >= 0) close(child.control);
    close(child.page);
    struct rusage usage;
    int status;
    bool terminal = reap(&child, child.deadline, &status, &usage);
    if (!terminal && child.pid > 0) {
        // INVARIANT: No other waiter or automatic reap can free this PID.
        // Only a pending wait permits forced cleanup, never a passing run.
        bool sent = kill(child.pid, SIGKILL) == 0;
        terminal = reap(&child, now() + 1000 * ms, &status, &usage);
        fprintf(stderr, "cleanup sent=%d terminal=%d\n", sent, terminal);
        matched = false;
    }
    char extra;
    bool eof = read(child.output, &extra, 1) == 0;
    close(child.output);
    long cpu;
    if (!terminal || !account(usage, &cpu) || !matched || !eof ||
        !WIFEXITED(status) || WEXITSTATUS(status) || now() >= child.deadline) return false;

    printf("%s ", name);
    if (trial == EARLY) printf("none ");
    else printf("%d ", (int)child.validation);
    printf("%s %u %u %u %u %d %ld %ld\n", child.trace, child.early, child.reads,
           child.writes, child.received, WEXITSTATUS(status), cpu, usage.ru_maxrss);
    return true;
}

int main(void) {
    // Clear automatic reaping before the sole owner creates any child.
    struct sigaction action = { .sa_handler = SIG_DFL };
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGCHLD, &action, NULL) || signal(SIGPIPE, SIG_IGN) == SIG_ERR) return 1;
    const char *cases[] = {
        "early", "partial-job", "wrong-role", "wrong-hash", "stale", "foreign", "malformed",
        "truncated", "late", "repeat", "revoke", "timeout", "release"
    };
    for (Trial trial = EARLY; trial <= RELEASE; trial++) {
        if (!run(trial, cases[trial])) {
            fprintf(stderr, "%s failed\n", cases[trial]);
            return 1;
        }
    }
    return 0;
}

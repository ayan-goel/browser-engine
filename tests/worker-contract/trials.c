#include "owner.h"
#include <Security/Security.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>

typedef struct {
    const char *name, *path, *rule;
    char mode;
} Trial;

typedef struct {
    int32_t identity;
    bool confirmed, released, published;
    char marks[3];
    long grace;
} Record;

static void report(const Trial *trial, const Worker *worker, const Record *seen) {
    bool exited = WIFEXITED(worker->status);
    printf("%s %d %s %d %d %d %s %d %ld %ld %ld\n", trial->name, seen->identity, seen->marks,
           seen->confirmed, seen->released, seen->published, exited ? "exit" : "signal",
           exited ? WEXITSTATUS(worker->status) : WTERMSIG(worker->status),
           seen->grace, worker->cpu, worker->peak);
}

static bool mark(Worker *worker, Record *seen, uint64_t until) {
    return receive(worker->output, seen->marks + strlen(seen->marks) - (seen->marks[0] == '-'),
                   1, until) == 1;
}

// Every path returns to the caller's single forced stop. Nothing here may
// treat a refusal as terminal evidence for the process itself.
static void exchange(const Trial *trial, Worker *worker, Operation *op, Record *seen) {
    uint64_t until = op->ticket.until;
    if (trial->mode == 'k') {
        // Leave the exited child unreaped so its number stays reserved.
        kill(worker->pid, SIGKILL);
        siginfo_t info;
        waitid(P_PID, (id_t)worker->pid, &info, WEXITED | WNOWAIT);
    }
    if (trial->mode == 'r') {
        // Stand in for another process that resumes the held child early.
        resume(worker);
        struct timespec pause = { .tv_nsec = 200 * (long)ms };
        nanosleep(&pause, NULL);
    }
    seen->identity = check_running(worker->pid, trial->rule);
    seen->confirmed = contract(worker, op, trial->rule);
    if (!seen->confirmed) return;
    bool spoke = mark(worker, seen, until);
    if (trial->mode == 'x') mark(worker, seen, until);
    if (trial->mode == 'e') {
        siginfo_t info;
        waitid(P_PID, (id_t)worker->pid, &info, WEXITED | WNOWAIT);
    }
    if (trial->mode == 'f') usleep(50000);
    uint32_t sum = 0;
    seen->released = deliver(worker, op, &sum, true);
    if (!spoke || !seen->released) return;
    if (trial->mode == 't') {
        if (!mark(worker, seen, until)) return;
        uint64_t begin = now();
        kill(worker->pid, SIGTERM);
        // Only a wait still pending after the grace shows resistance.
        if (!ended(worker, begin + 250 * ms)) seen->grace = (long)((now() - begin) / ms);
        return;
    }
    Reply reply;
    size_t size = receive(worker->output, &reply, sizeof reply, until);
    // The late case holds a complete, matching reply. Stop came first.
    bool lease = trial->mode != 'l';
    if (!answer(op, &reply.ticket, size == sizeof reply ? sizeof reply.ticket : 0,
                changed(worker), lease, now()) || reply.sum != sum) return;
    close(worker->input);
    worker->input = -1;
    char extra;
    bool terminal = ended(worker, until);
    Ending end = { terminal && WIFEXITED(worker->status) && !WEXITSTATUS(worker->status),
                   read(worker->output, &extra, 1) == 0, worker->measured };
    seen->published = publish(op, end, lease, now());
}

static bool run(const Trial *trial) {
    char mode = strchr("krl", trial->mode) ? 'n' : trial->mode;
    Worker worker;
    if (!start(&worker, trial->path, mode, true)) return false;
    Operation op = issue();
    Record seen = { .marks = "-" };
    exchange(trial, &worker, &op, &seen);
    bool terminal = !worker.pid || force(&worker);
    // Text already in the pipe shows which image ran before a refusal.
    char early;
    if (seen.marks[0] == '-' && read(worker.output, &early, 1) == 1) seen.marks[0] = early;
    discard(&worker);
    if (!terminal) return false;
    report(trial, &worker, &seen);
    return true;
}

int run_cases(void) {
    const Trial trials[] = {
        {"complete", TOOLS "Worker", RULE, 'n'},
        {"wrong-hash", TOOLS "Other", RULE, 'n'},
        {"wrong-team", TOOLS "Loose", LOOSE " and " TEAM, 'n'},
        {"loose-control", TOOLS "Loose", LOOSE, 'n'},
        {"foreign-team", TOOLS "Worker", PINNED " and " FOREIGN, 'n'},
        {"gone", TOOLS "Worker", RULE, 'k'},
        {"early-exit", TOOLS "Worker", RULE, 'e'},
        {"early-resume", TOOLS "Worker", RULE, 'r'},
        {"swapped-resume", TOOLS "Other", RULE, 'r'},
        {"exec", TOOLS "Worker", RULE, 'x'},
        {"fork", TOOLS "Worker", RULE, 'f'},
        {"resist", TOOLS "Worker", RULE, 't'},
        {"stale", TOOLS "Worker", RULE, 's'},
        {"late", TOOLS "Worker", RULE, 'l'},
        {"recovered", TOOLS "Worker", RULE, 'n'},
    };
    for (size_t i = 0; i < sizeof trials / sizeof *trials; i++) {
        if (!run(&trials[i])) {
            fprintf(stderr, "%s failed\n", trials[i].name);
            return 1;
        }
    }
    return 0;
}

static bool turn(const char *step) {
    // The harness changes files only between these two lines.
    char line[8];
    printf("%s\n", step);
    return !fflush(stdout) && fgets(line, sizeof line, stdin) && !strcmp(line, "go\n");
}

int run_swap(const char *name) {
    const Trial trial = {name, TOOLS "Worker", RULE, 'n'};
    int32_t before = check_static(trial.path, trial.rule);
    Worker worker;
    if (before || !turn("checked") || !start(&worker, trial.path, 'n', true)) return 1;
    Operation op = issue();
    Record seen = { .marks = "-" };
    if (turn("launched")) exchange(&trial, &worker, &op, &seen);
    bool terminal = !worker.pid || force(&worker);
    discard(&worker);
    if (terminal) report(&trial, &worker, &seen);
    return !terminal;
}

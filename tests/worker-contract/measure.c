#include "owner.h"
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>

enum { CONTROLS = 32, FORKS = 110000, SAMPLES = 300 };

int run_reuse(void) {
    // Hold one exited worker unreaped while the PID space wraps. Numbers
    // that were reaped must return, or the wrap proves nothing.
    Worker held;
    if (!start(&held, TOOLS "Worker", 'e', true) || !resume(&held)) return 1;
    siginfo_t info;
    if (waitid(P_PID, (id_t)held.pid, &info, WEXITED | WNOWAIT)) return 1;
    pid_t reserved = held.pid, freed[CONTROLS] = {0};
    unsigned forks = 0, collisions = 0, reissued = 0;
    uint64_t until = now() + 150000 * ms;
    while (forks < FORKS && now() < until) {
        pid_t pid = fork();
        if (!pid) _exit(0);
        if (pid < 0 || waitpid(pid, NULL, 0) != pid) return 1;
        if (pid == reserved) collisions++;
        for (unsigned i = 0; i < CONTROLS && forks >= CONTROLS; i++) reissued += pid == freed[i];
        if (forks < CONTROLS) freed[forks] = pid;
        forks++;
    }
    // The original wait still belongs to the original child. Afterwards
    // the owner holds no number and refuses to signal or wait again.
    bool own = ended(&held, 0) && WIFEXITED(held.status) && WEXITSTATUS(held.status) == 7;
    bool disarmed = !held.pid && !force(&held) && !resume(&held);
    discard(&held);
    printf("reuse %u %u %u %d %d\n", forks, collisions, reissued, own, disarmed);
    return 0;
}

static bool sample(bool checked, bool print) {
    uint64_t begin = now(), confirmed = 0;
    Operation op = issue();
    Worker worker;
    char marker;
    if (!start(&worker, TOOLS "Worker", 'n', checked)) return false;
    if (checked) {
        if (!contract(&worker, &op, RULE)) return false;
        confirmed = now();
    } else {
        // The baseline launches like today's owners. It skips the hold,
        // the check and the watch so the difference is their cost.
        op.phase = CONFIRMED;
    }
    uint32_t sum;
    Reply reply;
    if (receive(worker.output, &marker, 1, op.ticket.until) != 1 ||
        !deliver(&worker, &op, &sum, true) ||
        receive(worker.output, &reply, sizeof reply, op.ticket.until) != sizeof reply ||
        reply.sum != sum || !answer(&op, &reply.ticket, sizeof reply.ticket, false, true, now()))
        return false;
    close(worker.input);
    worker.input = -1;
    bool terminal = ended(&worker, op.ticket.until);
    discard(&worker);
    if (!terminal || worker.status) return false;
    if (print) printf("%s %llu %llu\n", checked ? "contract" : "plain", (now() - begin) / 1000,
                      checked ? (confirmed - begin) / 1000 : 0);
    return true;
}

int run_latency(void) {
    // Discard one warm-up of each kind, then alternate which goes first so
    // drift in machine load falls on both sides of every pair.
    if (!sample(true, false) || !sample(false, false)) return 1;
    for (int i = 0; i < SAMPLES; i++) {
        bool first = i % 2;
        if (!sample(first, true) || !sample(!first, true)) return 1;
        if (i % 10) continue;
        uint64_t begin = now();
        if (check_static(TOOLS "Worker", RULE)) return 1;
        printf("static %llu 0\n", (now() - begin) / 1000);
    }
    return 0;
}

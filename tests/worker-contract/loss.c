#include "owner.h"
#include <poll.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>

static bool occupy(Worker *worker, char mode) {
    Operation op = issue();
    uint32_t sum;
    char marks[2];
    // Mode i keeps a confirmed worker waiting for its first request.
    if (!start(worker, TOOLS "Worker", mode, true) || !contract(worker, &op, RULE) ||
        receive(worker->output, marks, 1, op.ticket.until) != 1) return false;
    return mode == 'i' || (deliver(worker, &op, &sum, true) &&
                           receive(worker->output, marks + 1, 1, op.ticket.until) == 1);
}

int run_caller(void) {
    Worker worker;
    if (!occupy(&worker, 'b')) return 1;
    printf("busy %d\n", worker.pid);
    fflush(stdout);
    // stdin is the lease. The harness kills its only writer without
    // sending anything, so this loop can end only by descriptor EOF.
    struct pollfd lease = { .fd = STDIN_FILENO, .events = POLLIN };
    int ready = poll(&lease, 1, 4000);
    char byte;
    bool lost = ready == 1 && read(STDIN_FILENO, &byte, 1) == 0;
    uint64_t begin = now();
    bool forced = force(&worker);
    uint64_t took = (now() - begin) / 1000;
    discard(&worker);
    bool matched = lost && forced && WIFSIGNALED(worker.status) &&
                   WTERMSIG(worker.status) == SIGKILL && worker.measured;
    printf("caller-loss %d signal %d %llu %ld %ld\n", lost,
           WIFSIGNALED(worker.status) ? WTERMSIG(worker.status) : 0, took, worker.cpu, worker.peak);
    return !matched;
}

int run_orphan(char mode) {
    Worker worker;
    if (!occupy(&worker, mode)) return 1;
    printf("busy %d\n", worker.pid);
    fflush(stdout);
    // The harness kills this owner here. No handler or cleanup may run.
    for (;;) pause();
}

int run_storm(void) {
    enum { CAP = 4, TOTAL = 64 };
    int before = dup(STDIN_FILENO);
    close(before);
    Slots slots = { .cap = CAP };
    Worker workers[CAP];
    Operation ops[CAP];
    uint32_t sums[CAP];
    unsigned done = 0, refused = 0, peak = 0, crossed = 0;
    uint64_t begin = now();
    while (done < TOTAL) {
        // Ask for every remaining launch at once. Only the cap decides.
        unsigned wanted = TOTAL - done, active = 0;
        for (unsigned i = 0; i < wanted; i++) {
            if (!reserve(&slots)) { refused++; continue; }
            Worker *worker = &workers[active];
            char marker;
            ops[active] = issue();
            if (!start(worker, TOOLS "Worker", 'n', true) || !contract(worker, &ops[active], RULE) ||
                receive(worker->output, &marker, 1, ops[active].ticket.until) != 1 ||
                !deliver(worker, &ops[active], &sums[active], true)) return 1;
            active++;
        }
        if (slots.live > peak) peak = slots.live;
        for (unsigned i = 0; i < active; i++) {
            Reply reply;
            Worker *worker = &workers[i];
            if (receive(worker->output, &reply, sizeof reply, ops[i].ticket.until) != sizeof reply)
                return 1;
            // Offer each reply to a live peer first. It must be refused.
            Operation peer = ops[(i + 1) % active];
            if (active > 1 && peer.phase == RELEASED &&
                !answer(&peer, &reply.ticket, sizeof reply.ticket, false, true, now())) crossed++;
            if (!answer(&ops[i], &reply.ticket, sizeof reply.ticket, changed(worker), true, now()) ||
                reply.sum != sums[i]) return 1;
            close(worker->input);
            worker->input = -1;
            bool terminal = ended(worker, ops[i].ticket.until);
            char extra;
            Ending end = { terminal && worker->status == 0,
                           read(worker->output, &extra, 1) == 0, worker->measured };
            bool shown = publish(&ops[i], end, true, now());
            discard(worker);
            retire(&slots, terminal, worker->measured);
            if (!shown) return 1;
            done++;
        }
    }
    int after = dup(STDIN_FILENO);
    close(after);
    bool childless = wait4(-1, NULL, WNOHANG, NULL) < 0 && errno == ECHILD;
    printf("storm %u %u %u %u %d %d %llu\n", done, peak, refused, crossed, childless,
           after - before, (now() - begin) / ms);
    return 0;
}

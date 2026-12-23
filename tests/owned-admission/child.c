#include "pipe.h"
#include <stdlib.h>

static bool report(Event *event, char kind) {
    event->kind = kind;
    return send_bytes(STDOUT_FILENO, event, sizeof *event);
}

static bool consume(Event *event, uint64_t until) {
    // Count every attempted page read at its only call site, including
    // failed reads. The parent sends one byte only after observing Y.
    if (now() >= until) return false;
    event->calls++;
    if (read(PAGE, &event->value, 1) != 1 || now() >= until) return false;
    event->bytes++;
    return report(event, 'P');
}

static bool run(void) {
    uint64_t deadline = now() + 5000 * ms;
    Event event = {0};
    Gate gate = { .expected.tag = "admit-1" };
    Grant *expected = &gate.expected;
    arc4random_buf(expected->nonce, sizeof expected->nonce);
    if (!report(&event, 'H') ||
        !send_bytes(STDOUT_FILENO, expected->nonce, sizeof expected->nonce)) return false;

    Assignment job;
    enum Result assigned = receive(STDIN_FILENO, &job, sizeof job, deadline);
    if (assigned == END) return report(&event, 'E');
    if (assigned == PARTIAL) return report(&event, 'D');
    if (assigned != FULL || !job.operation || job.until > deadline) return false;
    expected->operation = job.operation;
    expected->until = job.until;
    Grant grant;
    // The separate hard deadline allows a deliberately late grant to
    // reach the validator. It cannot extend the operation's authority.
    enum Result result = receive(STDIN_FILENO, &grant, sizeof grant, deadline);
    if (result == PARTIAL) return report(&event, 'D');
    if (result != FULL) return false;
    uint64_t checked = now();
    if (!accept_grant(&gate, &grant, sizeof grant, checked))
        return report(&event, checked >= job.until ? 'L' : 'D');
    if (!report(&event, 'G')) return false;

    char decision, extra;
    result = receive(STDIN_FILENO, &decision, 1, job.until);
    if (result == EXPIRED) return report(&event, 'T');
    if (result != FULL) return false;
    result = receive(STDIN_FILENO, &extra, 1, job.until);
    if (result != FULL && result != END) return false;
    if (!approve(&gate, decision, result == END, now()))
        return report(&event, decision == 'N' && result == END ? 'R' : 'D');
    return report(&event, 'Y') && consume(&event, job.until);
}

int main(void) {
    // Bound the final blocking read even if the parent disappears.
    alarm(5);
    return nonblocking(STDIN_FILENO) && run() ? 0 : 1;
}

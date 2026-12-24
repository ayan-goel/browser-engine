#include "policy.h"
#include <assert.h>
#include <stdio.h>

static const Ticket ticket = { .operation = 7, .until = 100, .nonce = {42} };
static const Observation good = { .identity = true };
static const Ending ended = { true, true, true };

static Operation at(Phase phase) {
    return (Operation){ ticket, phase };
}

static bool admit(Observation seen, uint64_t now) {
    Operation op = at(HELD);
    bool passed = confirm(&op, seen, now);
    // A refused confirmation must never be repaired by a second attempt.
    if (!passed) assert(op.phase == REFUSED && !confirm(&op, good, 1) && !release(&op, false, true, 1));
    return passed;
}

static bool reply(Ticket echo, size_t size, bool changed, bool lease, uint64_t now) {
    Operation op = at(RELEASED);
    bool passed = answer(&op, &echo, size, changed, lease, now);
    if (!passed) assert(!answer(&op, &ticket, sizeof ticket, false, true, 1));
    return passed;
}

static bool finish(Ending end, bool lease, uint64_t now) {
    Operation op = at(ANSWERED);
    return publish(&op, end, lease, now);
}

int main(void) {
    assert(admit(good, 99));
    assert(!admit(good, 100));
    assert(!admit((Observation){ 0 }, 1));
    assert(!admit((Observation){ .identity = true, .changed = true }, 1));
    assert(!admit((Observation){ .identity = true, .spoke = true }, 1));

    for (Phase phase = HELD; phase <= REFUSED; phase++) {
        Operation op = at(phase);
        assert(release(&op, false, true, 99) == (phase == CONFIRMED));
    }
    Operation op = at(CONFIRMED);
    assert(!release(&op, true, true, 1));
    op = at(CONFIRMED);
    assert(!release(&op, false, false, 1));
    op = at(CONFIRMED);
    assert(!release(&op, false, true, 100));

    assert(reply(ticket, sizeof ticket, false, true, 99));
    assert(!reply(ticket, sizeof ticket, false, true, 100));
    assert(!reply(ticket, sizeof ticket, true, true, 1));
    assert(!reply(ticket, sizeof ticket, false, false, 1));
    assert(!reply(ticket, sizeof ticket - 1, false, true, 1));
    for (size_t i = 0; i < sizeof ticket; i++) {
        Ticket changed = ticket;
        ((unsigned char *)&changed)[i] ^= 1;
        assert(!reply(changed, sizeof changed, false, true, 1));
    }

    assert(finish(ended, true, 99));
    assert(!finish(ended, true, 100) && !finish(ended, false, 1));
    assert(!finish((Ending){ false, true, true }, true, 1));
    assert(!finish((Ending){ true, false, true }, true, 1));
    assert(!finish((Ending){ true, true, false }, true, 1));

    // One below, at and above the cap, then recovery after one receipt.
    Slots slots = { .cap = 2 };
    assert(reserve(&slots) && reserve(&slots) && !reserve(&slots));
    retire(&slots, true, true);
    assert(reserve(&slots) && !reserve(&slots));
    retire(&slots, false, false);
    assert(slots.live == 2 && !reserve(&slots));
    retire(&slots, true, true);
    assert(slots.live == 1 && !reserve(&slots));
    slots = (Slots){ .cap = 2 };
    assert(reserve(&slots));
    retire(&slots, true, false);
    assert(!slots.live && !reserve(&slots));
    puts("Worker contract policy passed");
}

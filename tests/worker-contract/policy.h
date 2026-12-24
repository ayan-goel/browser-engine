#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

// Pure ADR 236 admission rules. No PID, clock or descriptor enters here,
// so Linux can check every refusal without the signed Mac fixtures.
typedef struct {
    uint64_t operation, until;
    unsigned char nonce[16];
} Ticket;
_Static_assert(sizeof(Ticket) == 32, "unexpected ticket padding");

typedef enum { HELD, CONFIRMED, RELEASED, ANSWERED, PUBLISHED, REFUSED } Phase;

typedef struct {
    Ticket ticket;
    Phase phase;
} Operation;

typedef struct {
    bool identity;  // The dynamic requirement check returned success.
    bool changed;   // An exec, fork or exit was observed on this child.
    bool spoke;     // Output arrived before the parent resumed the child.
} Observation;

typedef struct {
    bool clean, eof, measured;
} Ending;

// INVARIANT: Each step runs once and in order. Any refusal is terminal,
// so a later matching reply can never revive a spent operation.
static inline bool advance(Operation *op, Phase from, Phase to, bool ok) {
    bool passed = op->phase == from && ok;
    op->phase = passed ? to : REFUSED;
    return passed;
}

static inline bool confirm(Operation *op, Observation seen, uint64_t now) {
    return advance(op, HELD, CONFIRMED, seen.identity && !seen.changed && !seen.spoke &&
                                            now < op->ticket.until);
}

static inline bool release(Operation *op, bool changed, bool lease, uint64_t now) {
    return advance(op, CONFIRMED, RELEASED, !changed && lease && now < op->ticket.until);
}

static inline bool answer(Operation *op, const Ticket *echo, size_t size, bool changed,
                          bool lease, uint64_t now) {
    return advance(op, RELEASED, ANSWERED,
                   size == sizeof *echo && !memcmp(echo, &op->ticket, sizeof *echo) &&
                       !changed && lease && now < op->ticket.until);
}

static inline bool publish(Operation *op, Ending end, bool lease, uint64_t now) {
    // A complete reply is not enough. The same worker must also be gone,
    // with its own exit status and usage, before any byte is shown.
    return advance(op, ANSWERED, PUBLISHED, end.clean && end.eof && end.measured && lease &&
                                                now < op->ticket.until);
}

typedef struct {
    unsigned live, cap;
    bool closed;
} Slots;

static inline bool reserve(Slots *slots) {
    if (slots->closed || slots->live >= slots->cap) return false;
    slots->live++;
    return true;
}

static inline void retire(Slots *slots, bool terminal, bool measured) {
    // An unconfirmed child keeps its slot because it may still be running.
    // Missing usage frees the slot but still ends admission for the owner.
    if (terminal && slots->live) slots->live--;
    if (!terminal || !measured) slots->closed = true;
}

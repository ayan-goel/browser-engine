#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

// These two native fixtures use the same ABI. Every wire byte belongs
// to the comparison, including the version tag's terminating zero.
typedef struct {
    char tag[8];
    uint64_t operation, until;
    unsigned char nonce[16];
} Grant;
_Static_assert(sizeof(Grant) == 40, "unexpected grant padding");

typedef struct {
    Grant expected;
    enum { FRESH, ACCEPTED, SPENT } phase;
} Gate;

static inline bool accept_grant(Gate *gate, const Grant *grant, size_t size, uint64_t now) {
    bool match = gate->phase == FRESH && size == sizeof *grant &&
                 now < gate->expected.until && !memcmp(grant, &gate->expected, size);
    gate->phase = match ? ACCEPTED : SPENT;
    return match;
}

static inline bool approve(Gate *gate, char decision, bool eof, uint64_t now) {
    // INVARIANT: Even a refused decision spends the grant. Require EOF
    // before release so a second grant in the stream cannot be ignored.
    bool release = gate->phase == ACCEPTED && decision == 'Y' && eof &&
                   now < gate->expected.until;
    gate->phase = SPENT;
    return release;
}

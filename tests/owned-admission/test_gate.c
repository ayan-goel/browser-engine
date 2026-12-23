#include "gate.h"
#include <assert.h>
#include <stdio.h>

static const Grant expected = { .tag = "admit-1", .operation = 17, .until = 100, .nonce = {42} };

static void invalid_grant(Grant grant, size_t size, uint64_t now) {
    Gate gate = { .expected = expected };
    assert(!accept_grant(&gate, &grant, size, now));
    assert(!accept_grant(&gate, &expected, sizeof expected, 99));
    assert(!approve(&gate, 'Y', true, 99));
}

static Gate accepted(void) {
    Gate gate = { .expected = expected };
    assert(accept_grant(&gate, &expected, sizeof expected, 98));
    return gate;
}

int main(void) {
    // The clock is injected here so equality and one-tick differences
    // do not depend on the scheduler or pipe transit time.
    invalid_grant(expected, sizeof expected, 100);
    invalid_grant(expected, sizeof expected, 101);
    invalid_grant(expected, sizeof expected - 1, 99);
    invalid_grant(expected, sizeof expected + 1, 99);
    for (size_t i = 0; i < sizeof expected; i++) {
        Grant changed = expected;
        ((unsigned char *)&changed)[i] ^= 1;
        invalid_grant(changed, sizeof changed, 99);
    }

    Gate early = { .expected = expected };
    assert(!approve(&early, 'Y', true, 98));
    assert(!accept_grant(&early, &expected, sizeof expected, 99));
    Gate repeated = accepted();
    assert(!accept_grant(&repeated, &expected, sizeof expected, 99));
    assert(!approve(&repeated, 'Y', true, 99));
    Gate revoked = accepted();
    assert(!approve(&revoked, 'N', true, 99));
    assert(!approve(&revoked, 'Y', true, 99));
    Gate extra = accepted();
    assert(!approve(&extra, 'Y', false, 99));
    Gate expired = accepted();
    assert(!approve(&expired, 'Y', true, 100));
    Gate good = accepted();
    assert(approve(&good, 'Y', true, 99));
    assert(!approve(&good, 'Y', true, 99));
    puts("grant binding, terminal rejection, deadline and single use passed");
}

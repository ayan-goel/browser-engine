#include "../../crates/platform-macos/Renderer/Launcher/Transfer.h"
#include <assert.h>
#include <fcntl.h>
#include <stdio.h>

int main(void) {
    int lifetime[2];
    assert(pipe(lifetime) == 0);
    assert(fcntl(lifetime[0], F_SETFL, O_NONBLOCK) == 0);
    Transfer one = {.deadline = now() + 5000000000ULL, .caller = lifetime[0]};
    assert(active(&one));
    Transfer expired = {.deadline = now(), .caller = lifetime[0]};
    assert(!active(&expired) && !expired.stopped);
    // The client sends no data. Only a true EOF can count as retirement.
    assert(write(lifetime[1], "x", 1) == 1);
    assert(!active(&one) && !one.stopped);
    Transfer two = {.deadline = one.deadline, .caller = lifetime[0]};
    assert(active(&two));
    assert(close(lifetime[1]) == 0);
    assert(!active(&two) && two.stopped);
    assert(close(lifetime[0]) == 0);
    Transfer invalid = {.deadline = one.deadline, .caller = lifetime[0]};
    assert(!active(&invalid) && !invalid.stopped);
    puts("Renderer lifetime and deadline checks passed");
}

#include "../../../crates/platform-macos/Renderer/Launcher/Receive.h"
#include <assert.h>
#include <stdio.h>

// No processes are spawned here. Separate the proof read from the final
// EOF check just as the launcher does on either side of a confirmed stop.
static bool accepts(uint32_t before, uint32_t after, size_t length) {
    uint32_t wire[] = {before, after, 0};
    int stream[2];
    assert(pipe(stream) == 0);
    assert(write(stream[1], wire, length) == (ssize_t)length);
    close(stream[1]);
    uint64_t deadline = now() + 5000000000ULL;
    bool valid = checkpoint(stream[0], deadline) &&
                 collect(stream[0], NULL, 0, deadline, true);
    close(stream[0]);
    return valid;
}

int main(void) {
    assert(accepts(1, 76799, 8));
    assert(!accepts(1, 2, 0));
    assert(!accepts(1, 2, 7));
    assert(!accepts(1, 2, 9));
    assert(!accepts(0, 2, 8));
    assert(!accepts(2, 2, 8));
    assert(!accepts(2, 1, 8));
    assert(!accepts(1, 76800, 8));

    int frame[2];
    assert(pipe(frame) == 0);
    assert(!checkpoint(frame[0], now()));
    assert(write(frame[1], "x", 1) == 1);
    close(frame[1]);
    assert(!collect(frame[0], NULL, 0, now() + 5000000000ULL, true));
    close(frame[0]);
    puts("Paint progress pipe checks passed");
}

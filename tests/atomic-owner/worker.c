#include "study.h"
#include <signal.h>
#include <unistd.h>

_Noreturn void draw_tile(Mode mode, int reader, int writer) {
    // INVARIANT: No exec, allocation, framework or non-async-signal-safe
    // call in the copied process. Drop the owner's receipt and lease ends
    // before work. Bound the pause even if the owner unexpectedly exits.
    alarm(5);
    if (close(STDIN_FILENO) || close(STDOUT_FILENO) || close(STDERR_FILENO) ||
        close(reader) || signal(SIGTERM, mode == RESISTANT ? SIG_IGN : SIG_DFL) == SIG_ERR) {
        _exit(2);
    }

    // One monochrome checkerboard row per byte. The fourth row proves
    // progress after the termination disposition is in place.
    for (int y = 0; y < 8; ++y) {
        unsigned char row = 0;
        for (int x = 0; x < 8; ++x) {
            row |= ((x + y) & 1) << x;
        }
        if (write(writer, &row, 1) != 1) _exit(3);
        if (y == 3 && mode != FULL) {
            for (;;) pause();
        }
    }
    _exit(0);
}

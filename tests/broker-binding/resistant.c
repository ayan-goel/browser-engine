#include <signal.h>
#include <unistd.h>

// Only the second build links this constructor. The synthetic held reply
// already exits with status 1 after five seconds, even if TERM is ignored.
__attribute__((constructor)) static void ignore_term(void) {
    if (signal(SIGTERM, SIG_IGN) == SIG_ERR) {
        _exit(2);
    }
}

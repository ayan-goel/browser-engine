#include "owner.h"
#include <signal.h>
#include <stdio.h>

int main(int count, char **args) {
    // Automatic reaping would free a PID while this owner still holds it.
    struct sigaction action = { .sa_handler = SIG_DFL };
    sigemptyset(&action.sa_mask);
    if (count < 2 || sigaction(SIGCHLD, &action, NULL) || signal(SIGPIPE, SIG_IGN) == SIG_ERR)
        return 2;
    const char *name = args[1];
    int result = 2;
    if (!strcmp(name, "cases")) result = run_cases();
    else if (!strncmp(name, "swap-", 5)) result = run_swap(name);
    else if (!strcmp(name, "caller")) result = run_caller();
    else if (!strncmp(name, "orphan-", 7)) result = run_orphan(name[7]);
    else if (!strcmp(name, "storm")) result = run_storm();
    else if (!strcmp(name, "reuse")) result = run_reuse();
    else if (!strcmp(name, "latency")) result = run_latency();
    return fflush(stdout) ? 1 : result;
}

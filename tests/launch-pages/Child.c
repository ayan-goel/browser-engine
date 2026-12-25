// Exercise malformed replies with a private child, outside the signed service.
#include "../../crates/platform-macos/Renderer/Launcher/PageChild.h"
#include "../../crates/platform-macos/Renderer/Launcher/Transfer.h"
#include <assert.h>
#include <errno.h>
#include <limits.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static const uint8_t packet[45] = {'B', 'E', 4, 1, 1, [12] = 2, [20] = 3, [28] = 13};

static int tool(const char *mode) {
    assert(!strcmp(mode, "--page-sheets"));
    uint8_t header[45];
    assert(read(0, header, sizeof header) == sizeof header);
    uint8_t code = header[44];
    if (code == 1 || code == 7) {
        // Holding stdout open makes receipt of EOF on the independent
        // caller pipe the only way to acknowledge a successful stop.
        // Case 7 leaves the caller alive to force deadline cleanup.
        alarm(5);
        pause();
        return 1;
    }
    header[3] = code == 2 ? 5 : 4;
    header[28] = 0;
    if (code == 3) header[30] = 1;
    if (code == 4) header[20] = 4;
    assert(write(1, header, code == 5 ? 33 : 32) > 0);
    return code == 6 ? 1 : 0;
}

int main(int argc, char **argv) {
    if (argc == 5) return tool(argv[4]);
    char path[PATH_MAX];
    assert(argc == 1 && realpath(argv[0], path));
    RenderJob job = {.tab = 1, .document = 2, .request = 3, .mode = 1};
    int signal_pipe[2];
    assert(pipe(signal_pipe) == 0);
    Transfer bad = {.deadline = now() + 5000000000ULL, .caller = signal_pipe[0]};
    assert(write(signal_pipe[1], "x", 1) == 1);
    // Once consumed, an invalid signal must stay invalid during reap.
    if (active(&bad) || active(&bad) || bad.stopped) return 2;
    close(signal_pipe[0]);
    close(signal_pipe[1]);

    // These dispositions can release a PID without this owner's wait.
    // The control process has no other children or signal writers.
    struct sigaction previous;
    assert(sigaction(SIGCHLD, NULL, &previous) == 0);
    for (int mode = 0; mode < 2; mode++) {
        struct sigaction action = {.sa_handler = mode ? SIG_IGN : SIG_DFL,
                                   .sa_flags = mode ? 0 : SA_NOCLDWAIT};
        assert(sigaction(SIGCHLD, &action, NULL) == 0);
        int lease[2];
        assert(pipe(lease) == 0);
        PageRun refused = page_launch_confirmed(path, job, packet, sizeof packet, now() + 5000000000ULL,
                                                lease[0], ^{ exit(3); }, ^bool(pid_t pid) {
            (void)pid;
            exit(4);
        });
        assert(refused.receipt == 4 && !refused.pid && !refused.bytes && !refused.pending);
        close(lease[0]);
        close(lease[1]);
    }
    assert(sigaction(SIGCHLD, &previous, NULL) == 0);

    for (int code = 0; code <= 7; code++) {
        int life[2], input[2];
        assert(pipe(life) == 0 && pipe(input) == 0);
        uint8_t wire[sizeof packet];
        memcpy(wire, packet, sizeof packet);
        wire[44] = code;
        assert(write(input[1], wire, sizeof wire) == sizeof wire);
        close(input[1]);
        uint64_t deadline = now() + (code == 7 ? 250000000ULL : 5000000000ULL);
        uint8_t *request = page_receive(job, input[0], sizeof wire, deadline, life[0]);
        assert(request && !memcmp(wire, request, sizeof wire));
        close(input[0]);
        int writer = life[1];
        PageRun result = page_launch_confirmed(path, job, request, sizeof wire, deadline, life[0], ^{
            if (code == 1) close(writer);
        }, ^bool(pid_t pid) { return pid > 0; });
        free(request);
        assert(!result.pending && result.pid > 0 && waitpid(result.pid, NULL, WNOHANG) == -1 && errno == ECHILD);
        if (code == 0) {
            assert(result.receipt == 1 && result.count == 32 && result.bytes[3] == 4);
            free(result.bytes);
        } else {
            assert(result.receipt == (code == 1 ? 2 : 3) && !result.bytes && !result.count);
        }
        if (code == 7) assert(now() >= deadline);
        if (code != 1) close(writer);
        close(life[0]);
    }
    // A refused child has run nothing, gets nothing and is fully reaped.
    int life[2];
    assert(pipe(life) == 0);
    __block pid_t held = 0;
    PageRun refused = page_launch_confirmed(path, job, packet, sizeof packet, now() + 5000000000ULL,
                                            life[0], ^{ exit(5); }, ^bool(pid_t pid) {
        held = pid;
        return false;
    });
    assert(refused.receipt == 5 && !refused.pid && !refused.bytes && !refused.pending && held > 0);
    assert(waitpid(held, NULL, WNOHANG) == -1 && errno == ECHILD);
    close(life[0]);
    close(life[1]);
    // Eight exchanges and one refused child. The two refusals before any
    // launch count nothing. A listing could have missed all of these.
    LaunchCounts counts = page_launch_counts();
    assert(counts.started == 9 && counts.gone == 9 && counts.most == 1);
    puts("Verified typed rejection, cancellation and terminal child status");
}

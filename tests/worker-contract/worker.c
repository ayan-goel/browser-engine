#include "wire.h"
#include <mach-o/dyld.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <string.h>

// The first argument selects synthetic misbehavior. It confers nothing.
// Each marker identifies which signed image actually ran.
static char mode;

static void *watch_owner(void *unused) {
    (void)unused;
    // The owner is the only writer of stdin. Its death closes the pipe
    // even when the main thread is computing and never reads again.
    struct pollfd event = { .fd = STDIN_FILENO, .events = POLLHUP };
    while (poll(&event, 1, -1) < 0 || !(event.revents & POLLHUP)) usleep(1000);
    _exit(3);
}

static void busy(void) {
    if (mode == 'w') {
        pthread_t thread;
        if (pthread_create(&thread, NULL, watch_owner, NULL)) _exit(4);
    }
    if (write(STDOUT_FILENO, "B", 1) != 1) _exit(4);
    for (volatile unsigned long spin = 0;; spin++) {}
}

static int become_other(void) {
    char path[1024];
    uint32_t size = sizeof path;
    if (_NSGetExecutablePath(path, &size)) return 5;
    char *name = strrchr(path, '/');
    if (!name) return 5;
    strcpy(name, "/Other");
    char *args[] = {"Worker", "n", NULL}, *environment[] = {NULL};
    execve(path, args, environment);
    return 6;
}

int main(int count, char **args) {
    // Last resort if the owner dies and nobody can signal this worker.
    alarm(5);
    mode = count > 1 ? args[1][0] : 'n';
    if (mode == 'e') return 7;
    if (mode == 't') signal(SIGTERM, SIG_IGN);
    char marker = MARKER;
    if (write(STDOUT_FILENO, &marker, 1) != 1) return 4;
    if (mode == 'x') return become_other();
    if (mode == 'f' && fork() == 0) _exit(0);

    static Request request;
    if (receive(STDIN_FILENO, &request, sizeof request, UINT64_MAX) != sizeof request) return 0;
    if (mode == 't' || mode == 'b' || mode == 'w') busy();
    Reply reply = { request.ticket, checksum(request.page), MARKER, {0} };
    if (mode == 's') reply.ticket.operation--;
    if (write(STDOUT_FILENO, &reply, sizeof reply) != sizeof reply) return 4;
    // Linger until the owner closes its end so every early Stop finds a
    // live child and cannot be satisfied by a racing exit.
    char extra;
    return read(STDIN_FILENO, &extra, 1) == 0 ? 0 : 4;
}

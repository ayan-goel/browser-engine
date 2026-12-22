// Compile the exact private transfer helpers into this standalone control.
// The packaged app and its signed child never compile the fixture below.
#define PACKAGED_RENDERER 1
#include "../../crates/platform-macos/Renderer/Launcher/Child.c"
#include <assert.h>
#include <limits.h>
#include <stdlib.h>
#include <string.h>

static void channels(int lifetime[2], int data[2]) {
    assert(pipe(lifetime) == 0 && pipe(data) == 0);
    assert(fcntl(lifetime[0], F_SETFL, O_NONBLOCK) == 0);
}

static void close_pair(int pair[2]) {
    assert(close(pair[0]) == 0 && close(pair[1]) == 0);
}

// Only a single-threaded test owner forks. Use the first data byte as
// the barrier. No writer sends an explicit cancellation notification.
static pid_t caller(int lifetime[2], int fd, bool receive) {
    pid_t pid = fork();
    assert(pid >= 0);
    if (!pid) {
        alarm(5);
        uint8_t value = 42;
        int n = receive ? read(fd, &value, 1) : write(fd, &value, 1);
        _exit(n == 1 && value == 42 ? 0 : 1);
    }
    assert(close(lifetime[1]) == 0);
    return pid;
}

static void verify_exit(int fd, pid_t pid) {
    int status;
    assert(waitpid(pid, &status, 0) == pid && WIFEXITED(status) && WEXITSTATUS(status) == 0);
    assert(close(fd) == 0);
}

static void interrupted_write(void) {
    int lifetime[2], data[2];
    channels(lifetime, data);
    pid_t owner = caller(lifetime, data[0], true);
    Transfer transfer = {.deadline = now() + 5000000000ULL, .caller = lifetime[0]};
    // Keep our reader open. Only one byte drains from the full-size
    // request, so a broken data pipe cannot explain the stopped write.
    static const uint8_t request[(1 << 20) + 32] = {42};
    assert(!send_packet(data[1], request, sizeof request, &transfer));
    assert(transfer.stopped && now() < transfer.deadline);
    verify_exit(lifetime[0], owner);
    close_pair(data);
}

static void interrupted_read(void) {
    int lifetime[2], data[2];
    channels(lifetime, data);
    pid_t owner = caller(lifetime, data[1], false);
    Transfer transfer = {.deadline = now() + 5000000000ULL, .caller = lifetime[0]};
    uint8_t output[32];
    // The caller leaves an incomplete prefix. We retain the data writer
    // so neither a valid frame nor EOF can end the read.
    assert(!collect_active(data[0], output, sizeof output, &transfer, true));
    assert(transfer.stopped && now() < transfer.deadline);
    verify_exit(lifetime[0], owner);
    close_pair(data);
}

static void owned_child(const char *path) {
    int lifetime[2], trigger[2];
    channels(lifetime, trigger);
    pid_t owner = caller(lifetime, trigger[0], true);
    const int release = trigger[1];
    uint8_t request[32] = {42}, output[32] = {0};
    RenderJob job = {.tab = 2, .document = 1, .request = 3, .mode = 2};
    uint64_t deadline = now() + 5000000000ULL;
    Measurement result = render_once(path, job, deadline, lifetime[0], ^{
        uint8_t value = 42;
        assert(write(release, &value, 1) == 1);
    }, request, sizeof request, output, sizeof output);
    verify_exit(lifetime[0], owner);
    close_pair(trigger);
    assert(result.cancelled && result.pid > 0 && now() < deadline);
    // The match must already have been reaped by the real owner.
    assert(waitpid(result.pid, NULL, WNOHANG) == -1 && errno == ECHILD);
    for (size_t i = 0; i < sizeof output; ++i) assert(output[i] == 0);
}

int main(int argc, char **argv) {
    if (argc == 5 && strcmp(argv[4], "--raster") == 0) {
        // The synthetic tool keeps its output pipe open until terminated.
        // A deadline or normal exit is never a valid stop receipt.
        alarm(5);
        pause();
        return 1;
    }
    char path[PATH_MAX];
    assert(argc == 1 && realpath(argv[0], path));
    interrupted_write();
    interrupted_read();
    owned_child(path);
    puts("Caller exit interrupted data pipes and the launcher reaped its child");
}

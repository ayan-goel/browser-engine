#include "Reader.h"
#include <string.h>
#include <sys/resource.h>
#include <unistd.h>

static bool restrict_limit(int resource, rlim_t ceiling) {
    struct rlimit limits;
    if (getrlimit(resource, &limits) != 0) return false;
    rlim_t target = limits.rlim_cur < ceiling ? limits.rlim_cur : ceiling;
    limits.rlim_cur = limits.rlim_max = target;
    return setrlimit(resource, &limits) == 0 && getrlimit(resource, &limits) == 0 &&
           limits.rlim_cur == target && limits.rlim_max == target;
}

int main(int argc, char **argv) {
    // Keep stricter inherited limits. No fixture data comes from the pipes.
    if (!restrict_limit(RLIMIT_FSIZE, 0) || !restrict_limit(RLIMIT_CPU, 3)) return 1;
    if (argc != 2 || (strcmp(argv[1], "L") && strcmp(argv[1], "I"))) return 2;
    void *session = reader_new();
    const ReaderHeader *start = reader_event(session, "resize", 480, 240);
    if (!start) return 3;
    reader_release(start);
    // The failed Back targets home. Idle replacements target the guide.
    bool idle = argv[1][0] == 'I';
    const char *action = idle ? "open:guide.html" : "reload";
    const ReaderHeader *pending = reader_event(session, action, 0, 0);
    if (!pending || !pending->pending) return 4;
    reader_release(pending);
    ReaderJob *job = reader_dispatch(session);
    if (!job) return 5;
    reader_prepare(job);

    // Loading holds a prepared job short of delivery. Idle requires a real
    // rendered guide in this process before its lifetime can back the host.
    if (idle) {
        const ReaderHeader *page = NULL;
        if (!reader_deliver(session, job, &page) || !page || page->error ||
            strcmp(page->url, "fixture://reader/guide.html") ||
            !reader_pixels(session, page->generation, 480, 240, 1)) return 6;
        reader_release(page);
    }
    struct rusage usage;
    if (getrusage(RUSAGE_SELF, &usage) || usage.ru_maxrss > 256 * 1024 * 1024) return 7;
    char command;
    if (write(STDOUT_FILENO, "R", 1) != 1 || read(STDIN_FILENO, &command, 1) != 1 ||
        command != 'X') return 8;
    // Simulate abrupt loss with live Rust state and no reply or teardown.
    _exit(79);
}

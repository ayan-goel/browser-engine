#include <fcntl.h>
#include <limits.h>
#include <signal.h>
#include <stdint.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int channel(int fd, int access, int kind) {
    struct stat info;
    return !fstat(fd, &info) && (info.st_mode & S_IFMT) == kind &&
           (fcntl(fd, F_GETFL) & O_ACCMODE) == access;
}

int main(int argc, char **argv, char **env) {
    char path[PATH_MAX];
    if (argc != 5 || strcmp(argv[1], "1") || strcmp(argv[2], "2") ||
        strcmp(argv[3], "3") || strcmp(argv[4], "--page-sheets") ||
        *env || !getcwd(path, sizeof path) || strcmp(path, "/")) return 1;
    if (!channel(0, O_RDONLY, S_IFIFO) || !channel(1, O_WRONLY, S_IFIFO) ||
        !channel(2, O_WRONLY, S_IFCHR)) return 2;
    // The driver deliberately leaves a high descriptor inheritable.
    for (int fd = 3; fd < getdtablesize(); fd++) {
        if (fcntl(fd, F_GETFD) != -1) return 3;
    }

    uint8_t wire[45], extra;
    if (read(0, wire, sizeof wire) != sizeof wire || read(0, &extra, 1)) return 4;
    switch (wire[44]) {
    case 1:
    case 2:
        // The independent lease or deadline must terminate a stalled reply.
        alarm(5);
        pause();
        return 5;
    case 6:
        // Publish a malformed reply only once SIGTERM is ignored. The
        // owner must retire while this child still holds stdout open.
        if (signal(SIGTERM, SIG_IGN) == SIG_ERR) return 7;
        wire[20]++;
        if (write(1, wire, 32) != 32) return 8;
        usleep(800000);
        return 0;
    case 3:
        wire[20]++;
        break;
    }
    wire[3] = 4;
    wire[28] = 0;
    if (write(1, wire, 32) != 32) return 6;
    return wire[44] == 4;
}

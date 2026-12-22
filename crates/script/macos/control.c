// Perform one known operation so that every zero in observe.py has a
// working counterpart. Uses synthetic bytes and no address or network.
#include <fcntl.h>
#include <mach/mach.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

int main(int count, char **args) {
    if (count != 3) return 2;
    if (!strcmp(args[1], "none")) return 0;
    if (!strcmp(args[1], "socket")) {
        // Leave the pair open so the kernel's descriptor list shows it.
        int pair[2];
        if (socketpair(AF_UNIX, SOCK_STREAM, 0, pair)) return 1;
        return send(pair[0], "x", 1, 0) == 1 ? 0 : 1;
    }
    if (!strcmp(args[1], "file")) {
        int file = open(args[2], O_WRONLY | O_CREAT | O_EXCL, 0600);
        char block[8192] = {1};
        if (file < 0 || write(file, block, sizeof block) != sizeof block) return 1;
        return fsync(file);
    }
    if (!strcmp(args[1], "message")) {
        mach_port_t port;
        if (mach_port_allocate(mach_task_self(), MACH_PORT_RIGHT_RECEIVE, &port)) return 1;
        mach_msg_header_t message = {
            .msgh_bits = MACH_MSGH_BITS(MACH_MSG_TYPE_MAKE_SEND, 0),
            .msgh_size = sizeof message,
            .msgh_remote_port = port,
        };
        return mach_msg(&message, MACH_SEND_MSG | MACH_SEND_TIMEOUT, sizeof message, 0,
                        MACH_PORT_NULL, 0, MACH_PORT_NULL);
    }
    if (!strcmp(args[1], "shared"))
        return mmap(NULL, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0) == MAP_FAILED;
    if (!strcmp(args[1], "child")) {
        pid_t child = fork();
        if (child == 0) _exit(0);
        return child < 0 || waitpid(child, NULL, 0) != child;
    }
    return 2;
}

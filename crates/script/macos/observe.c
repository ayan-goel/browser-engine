// Count what one worker asks the system to do, without administrator rights.
// Loaded only into test processes. Reports numbers, never an argument, a
// path or a byte of any buffer.
#include <errno.h>
#include <fcntl.h>
#include <libproc.h>
#include <mach/mach.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdatomic.h>
#include <stdint.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <unistd.h>

enum { SOCKETS, SENDS, MESSAGES, FILES, SHARED, CHILDREN, PIPE_WRITES, PIPE_BYTES, CALLS };
static _Atomic uint64_t calls[CALLS];
static task_events_info_data_t before;
static struct rusage_info_v4 usage;
static const int REPORT = 3;

#define COUNT(slot, amount) atomic_fetch_add_explicit(&calls[slot], (amount), memory_order_relaxed)
#define INTERPOSE(replacement, original)                                              \
    __attribute__((used, section("__DATA,__interpose"))) static const struct {        \
        const void *to, *from;                                                        \
    } entry_##original = { (const void *)replacement, (const void *)original }

static int count_socket(int a, int b, int c) { COUNT(SOCKETS, 1); return socket(a, b, c); }
static int count_socketpair(int a, int b, int c, int *d) { COUNT(SOCKETS, 1); return socketpair(a, b, c, d); }
static int count_connect(int a, const struct sockaddr *b, socklen_t c) { COUNT(SOCKETS, 1); return connect(a, b, c); }
static int count_bind(int a, const struct sockaddr *b, socklen_t c) { COUNT(SOCKETS, 1); return bind(a, b, c); }
static ssize_t count_sendto(int a, const void *b, size_t c, int d, const struct sockaddr *e, socklen_t f) {
    COUNT(SENDS, 1);
    return sendto(a, b, c, d, e, f);
}
static ssize_t count_send(int a, const void *b, size_t c, int d) { COUNT(SENDS, 1); return send(a, b, c, d); }
static ssize_t count_sendmsg(int a, const struct msghdr *b, int c) { COUNT(SENDS, 1); return sendmsg(a, b, c); }
static mach_msg_return_t count_mach_msg(mach_msg_header_t *a, mach_msg_option_t b, mach_msg_size_t c,
                                        mach_msg_size_t d, mach_port_name_t e, mach_msg_timeout_t f,
                                        mach_port_name_t g) {
    if (b & MACH_SEND_MSG) COUNT(MESSAGES, 1);
    return mach_msg(a, b, c, d, e, f, g);
}
static ssize_t count_write(int a, const void *b, size_t c) {
    ssize_t written = write(a, b, c);
    COUNT(PIPE_WRITES, 1);
    if (written > 0) COUNT(PIPE_BYTES, (uint64_t)written);
    return written;
}
static ssize_t count_writev(int a, const struct iovec *b, int c) {
    ssize_t written = writev(a, b, c);
    COUNT(PIPE_WRITES, 1);
    if (written > 0) COUNT(PIPE_BYTES, (uint64_t)written);
    return written;
}
static ssize_t count_pwrite(int a, const void *b, size_t c, off_t d) { COUNT(FILES, 1); return pwrite(a, b, c, d); }
static int count_open(const char *path, int flags, ...) {
    // Every descriptor opened for writing is a possible destination.
    if (flags & (O_WRONLY | O_RDWR | O_CREAT)) COUNT(FILES, 1);
    va_list rest;
    va_start(rest, flags);
    int mode = flags & O_CREAT ? va_arg(rest, int) : 0;
    va_end(rest);
    return open(path, flags, mode);
}
static void *count_mmap(void *a, size_t b, int c, int d, int e, off_t f) {
    // A shared writable mapping could carry bytes without a write call.
    if ((d & MAP_SHARED) && (c & PROT_WRITE)) COUNT(SHARED, 1);
    return mmap(a, b, c, d, e, f);
}
static int count_spawn(pid_t *a, const char *b, const posix_spawn_file_actions_t *c,
                       const posix_spawnattr_t *d, char *const e[], char *const f[]) {
    COUNT(CHILDREN, 1);
    return posix_spawn(a, b, c, d, e, f);
}
static pid_t count_fork(void) { COUNT(CHILDREN, 1); return fork(); }

INTERPOSE(count_socket, socket);
INTERPOSE(count_socketpair, socketpair);
INTERPOSE(count_connect, connect);
INTERPOSE(count_bind, bind);
INTERPOSE(count_sendto, sendto);
INTERPOSE(count_send, send);
INTERPOSE(count_sendmsg, sendmsg);
INTERPOSE(count_mach_msg, mach_msg);
INTERPOSE(count_write, write);
INTERPOSE(count_writev, writev);
INTERPOSE(count_pwrite, pwrite);
INTERPOSE(count_open, open);
INTERPOSE(count_mmap, mmap);
INTERPOSE(count_spawn, posix_spawn);
INTERPOSE(count_fork, fork);

static void events(task_events_info_data_t *info) {
    mach_msg_type_number_t count = TASK_EVENTS_INFO_COUNT;
    if (task_info(mach_task_self(), TASK_EVENTS_INFO, (task_info_t)info, &count) != KERN_SUCCESS) _exit(90);
}

static uint64_t sockets(void) {
    struct proc_fdinfo open_files[256];
    int size = proc_pidinfo(getpid(), PROC_PIDLISTFDS, 0, open_files, sizeof open_files);
    // A refused or truncated listing cannot support a zero.
    if (size <= 0 || size == (int)sizeof open_files) _exit(91);
    uint64_t found = 0;
    for (size_t i = 0; i < (size_t)size / sizeof *open_files; i++)
        found += open_files[i].proc_fdtype == PROX_FDTYPE_SOCKET;
    return found;
}

__attribute__((constructor)) static void begin(void) {
    // Keep the report descriptor away from any child and out of the page's
    // standard streams. Reset counts so only the program itself is measured.
    if (fcntl(REPORT, F_SETFD, FD_CLOEXEC) != 0) _exit(92);
    if (proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&usage) != 0) _exit(93);
    for (int i = 0; i < CALLS; i++) atomic_store(&calls[i], 0);
    events(&before);
}

__attribute__((destructor)) static void finish(void) {
    task_events_info_data_t after;
    events(&after);
    struct rusage_info_v4 end;
    if (proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&end) != 0) _exit(93);
    uint64_t record[CALLS + 6];
    for (int i = 0; i < CALLS; i++) record[i] = atomic_load(&calls[i]);
    // These come from the kernel, so a raw system call cannot avoid them.
    record[CALLS] = sockets();
    record[CALLS + 1] = (uint64_t)(uint32_t)(after.messages_sent - before.messages_sent);
    record[CALLS + 2] = (uint64_t)(uint32_t)(after.syscalls_unix - before.syscalls_unix);
    record[CALLS + 3] = end.ri_diskio_byteswritten - usage.ri_diskio_byteswritten;
    record[CALLS + 4] = end.ri_logical_writes - usage.ri_logical_writes;
    record[CALLS + 5] = end.ri_lifetime_max_phys_footprint;
    if (write(REPORT, record, sizeof record) != (ssize_t)sizeof record) _exit(94);
}

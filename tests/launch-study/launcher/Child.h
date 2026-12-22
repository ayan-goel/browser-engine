#include <stdbool.h>
#include <stdint.h>
#include <sys/types.h>

typedef struct {
    pid_t pid;
    int spawn_error;
    uint64_t spawn_ns;
    uint64_t child_ns;
} Measurement;

Measurement run_child(const char *path, uint64_t operation, bool cancel,
                      const void *request, size_t length, void *output, size_t expected);

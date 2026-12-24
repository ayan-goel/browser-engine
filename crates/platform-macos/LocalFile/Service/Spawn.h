#pragma once
#include <stdint.h>
#include <sys/types.h>

// Start one worker with only the two pipe ends. Returns zero or an errno.
int local_spawn(const char *path, uint32_t document, int input, int output, pid_t *pid);

// Block until the child exits but leave it unreaped, so its PID stays ours.
int local_await(pid_t pid);

// Collect the child. Returns its exit code, or the negated signal number.
int local_reap(pid_t pid);

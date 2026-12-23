#pragma once
#include <stdint.h>
#include <sys/types.h>

int spawn_suspended(const char *path, int input, int output, pid_t *child);
int32_t check_guest(pid_t child, const char *role, const char *hash);

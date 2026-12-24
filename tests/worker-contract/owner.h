#pragma once
#include "wire.h"
#include <sys/resource.h>
#include <sys/types.h>

typedef struct {
    pid_t pid;
    int input, output, watch;
    bool changed;
    int status;
    long cpu, peak;
    bool measured;
} Worker;

// check_static validates a file before launch. check_running validates the
// process named by a PID that only this owner can reap.
int32_t check_static(const char *path, const char *rule);
int32_t check_running(pid_t pid, const char *rule);

bool start(Worker *worker, const char *path, char mode, bool held);
bool resume(Worker *worker);
bool changed(Worker *worker);
bool silent(const Worker *worker);
bool ended(Worker *worker, uint64_t until);
bool force(Worker *worker);
void discard(Worker *worker);
bool contract(Worker *worker, Operation *op, const char *rule);
bool deliver(Worker *worker, Operation *op, uint32_t *sum, bool lease);
Operation issue(void);

int run_cases(void);
int run_swap(const char *name);
int run_caller(void);
int run_orphan(char mode);
int run_storm(void);
int run_reuse(void);
int run_latency(void);

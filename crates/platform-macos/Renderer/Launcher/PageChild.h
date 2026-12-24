#pragma once
#include "Child.h"

typedef struct {
    int32_t receipt;
    pid_t pid;
    uint8_t *bytes;
    size_t count;
    // Local only. A retired service may still owe one terminal wait.
    bool pending;
} PageRun;

// Both buffers are caller-owned malloc allocations. Only a complete run
// transfers response bytes. The request stays borrowed until launch returns.
uint8_t *page_receive(RenderJob job, int source, size_t count, uint64_t deadline, int caller);
PageRun page_launch(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                    uint64_t deadline, int caller, void (^sent)(void));

// Launch suspended and resume only after confirm accepts the running image.
// The block sees a child that has received nothing but its pipes, null
// stderr and the numbers of this operation.
typedef bool (^PageConfirm)(pid_t pid);
PageRun page_launch_confirmed(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                              uint64_t deadline, int caller, void (^sent)(void),
                              PageConfirm confirm);

// Only the ordinary owner can hand off a pending wait. Never signal here.
bool page_still_pending(pid_t pid);

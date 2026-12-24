#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <sys/types.h>

typedef struct {
    pid_t pid;
    int spawn_error;
    uint64_t spawn_ns;
    uint64_t child_ns;
    long cpu_us;
    long peak_bytes;
    bool cancelled;
    // Never resumed by this owner, so no CPU charge can be required.
    bool held;
} Measurement;

typedef struct {
    uint64_t tab;
    uint64_t document;
    uint64_t request;
    uint32_t mode;
} RenderJob;

typedef enum {
    RunNormally,
    StopBeforeInput,
    StopDuringPaint,
    ExpectEarlyExit
} StopPoint;

#ifdef PACKAGED_RENDERER
Measurement render_once(const char *path, RenderJob job, uint64_t deadline, int caller,
                        void (^sent)(void),
                        const void *request, size_t length, void *output, size_t expected);
#else
Measurement run_child(const char *path, RenderJob job, StopPoint stop,
                      const void *request, size_t length, void *output, size_t expected);
#endif

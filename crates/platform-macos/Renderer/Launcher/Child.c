#include "Process.h"
#include "Receive.h"

static bool finish(pid_t pid, Transfer *transfer, bool complete, StopPoint stop,
                   Measurement *sample) {
    Termination termination;
    bool normal = complete && stop != StopBeforeInput && stop != StopDuringPaint;
    if (!reap(pid, transfer, normal, sample, &termination) || now() >= transfer->deadline)
        return false;
    int status = termination.status;
    bool signalled = termination.signalled;
    // Only this owner's confirmed kill and matching wait status can
    // acknowledge a client cancellation. A timeout is never a stop.
    if (transfer->stopped) {
        sample->cancelled = signalled && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL &&
                            within_budget(sample);
        return false;
    }
    if (!complete) return false;
    // A pre-input stop may precede the first CPU charge. Require real
    // usage for the painting child and retain the normal frame peak check.
    if (stop != StopBeforeInput && (sample->peak_bytes <= 0 || sample->peak_bytes > (256L << 20)))
        return false;
    if (stop == RunNormally)
        return WIFEXITED(status) && WEXITSTATUS(status) == 0 &&
               sample->cpu_us > 0 && sample->cpu_us <= 3000000L;
    if (stop != StopBeforeInput && (sample->cpu_us <= 0 || sample->cpu_us > 3000000L)) return false;
    // Only a voluntary exit after the fixed raster and access checks proves
    // loss before delivery. Neither timeout cleanup nor a crash qualifies.
    if (stop == ExpectEarlyExit) return WIFEXITED(status) && WEXITSTATUS(status) == 73;
    return signalled && WIFSIGNALED(status) && WTERMSIG(status) == SIGKILL;
}

#ifdef PACKAGED_RENDERER
Measurement render_once(const char *path, RenderJob job, uint64_t deadline, int caller,
                        void (^sent)(void),
                        const void *request, size_t length, void *output, size_t expected) {
    const StopPoint stop = RunNormally;
    const uint64_t begin = now();
    if (caller < 3 || !sent || deadline <= begin || deadline - begin > 5000000000ULL)
        return (Measurement){0};
    // The sealed package has no stop fixtures, progress pipe or early-exit
    // controls. Only validated scan and raster jobs can reach its tool.
    if (!job.tab || !job.document || !job.request || job.mode < 2 || job.mode > 4 ||
        !request || !output || expected < 32 || expected > (16U << 20) + (64U << 10) + 36)
        return (Measurement){0};
#else
Measurement run_child(const char *path, RenderJob job, StopPoint stop,
                      const void *request, size_t length, void *output, size_t expected) {
    const int caller = -1;
    const uint64_t begin = now(), deadline = begin + 5000000000ULL;
#endif
    Measurement failure = {0}, sample = {0};
    int input[2], output_pipe[2], progress[2] = {-1, -1};
    Transfer transfer = {.deadline = deadline, .caller = caller};
    if (!active(&transfer)) return failure;
    // INVARIANT: Reject before opening pipes or launching a process.
    // The v2 payload budget excludes its fixed operation header.
    if (length < 32 || length > (1U << 20) + 32) {
        failure.spawn_error = EMSGSIZE;
        return failure;
    }
    if (pipe(input) != 0) return failure;
    if (pipe(output_pipe) != 0) {
        close(input[0]);
        close(input[1]);
        return failure;
    }
    if (stop == StopDuringPaint && pipe(progress) != 0) {
        close(input[0]);
        close(input[1]);
        close(output_pipe[0]);
        close(output_pipe[1]);
        return failure;
    }
    char *mode = job.mode == 2 ? "--raster" : job.mode == 3 ? "--sheets" : "--images";
    uint64_t before = now();
    int error = start(path, job, input[0], output_pipe[1], progress[1], mode, &sample.pid);
    sample.spawn_ns = now() - before;
    if (error) failure.spawn_error = error;
    close(input[0]);
    close(output_pipe[1]);
    if (stop == StopDuringPaint) close(progress[1]);

    // Keep stdin open only for the pre-input stop. The paint control
    // requires the full packet and EOF before the guest can make progress.
    bool complete = !error;
    if (stop != StopBeforeInput) {
        complete = complete && send_packet(input[1], request, length, &transfer);
        close(input[1]);
#ifdef PACKAGED_RENDERER
        if (complete && job.mode == 2) sent();
#endif
        if (stop == StopDuringPaint)
            complete = complete && checkpoint(progress[0], deadline);
        else if (stop == ExpectEarlyExit)
            complete = complete && collect(output_pipe[0], NULL, 0, deadline, true);
        else
            complete = complete && collect_active(output_pipe[0], output, expected, &transfer, true);
    }
    bool valid = !error && finish(sample.pid, &transfer, complete, stop, &sample);
    if (stop == StopBeforeInput) close(input[1]);
    if (stop == StopDuringPaint) {
        valid = valid && collect(progress[0], NULL, 0, deadline, true) &&
                collect(output_pipe[0], NULL, 0, deadline, true);
        close(progress[0]);
    }
    close(output_pipe[0]);
    sample.child_ns = now() - begin;
    if (sample.cancelled && now() < deadline) return sample;
    return valid && now() < deadline && active(&transfer) ? sample : failure;
}

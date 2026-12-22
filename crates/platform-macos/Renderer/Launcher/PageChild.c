#include "PageChild.h"
#include "PagePacket.h"
#include "Process.h"

enum { Complete = 1, Stopped = 2, Failed = 3, Refused = 4, Unconfirmed = 6 };

uint8_t *page_receive(RenderJob job, int source, size_t count, uint64_t deadline, int caller) {
    Transfer transfer = {.deadline = deadline, .caller = caller};
    uint8_t header[Header];
    // INVARIANT: No variable allocation, signature work or child until
    // the scalar call and its independently received header agree.
    if (!valid_call(job, count, deadline) || source == caller || !reader(caller) ||
        !reader(source) || !collect_active(source, header, Header, &transfer, false) ||
        !request_matches(job, header, count)) return NULL;
    return receive_body(source, header, &transfer);
}

static int32_t disposition(Measurement *sample, Transfer *transfer, bool complete) {
    Termination end;
    // A missed deadline forbids publication even when cleanup succeeds.
    // Only a terminal wait for this exact child releases the service.
    if (!reap(sample->pid, transfer, complete, sample, &end)) return Unconfirmed;
    if (!within_budget(sample) || now() >= transfer->deadline) return Failed;
    if (transfer->stopped && end.signalled && WIFSIGNALED(end.status) &&
        WTERMSIG(end.status) == SIGKILL) return Stopped;
    return complete && WIFEXITED(end.status) && WEXITSTATUS(end.status) == 0 &&
           sample->cpu_us > 0 && active(transfer) ? Complete : Failed;
}

PageRun page_launch(const char *path, RenderJob job, const uint8_t *bytes, size_t count,
                    uint64_t deadline, int caller, void (^sent)(void)) {
    PageRun result = {.receipt = Refused};
    Transfer transfer = {.deadline = deadline, .caller = caller};
    if (!path || !sent || !bytes || !valid_call(job, count, deadline) ||
        !request_matches(job, bytes, count) || !reader(caller) || !active(&transfer))
        return result;

    int input[2], output[2];
    if (pipe(input)) return result;
    if (pipe(output)) {
        close(input[0]);
        close(input[1]);
        return result;
    }
    Measurement sample = {0};
    char *mode = job.mode == 1 ? "--page-sheets" : job.mode == 2 ? "--page-images" : "--page";
    bool spawned = active(&transfer) &&
                   !start(path, job, input[0], output[1], -1, mode, &sample.pid);
    close(input[0]);
    close(output[1]);
    bool delivered = spawned && send_packet(input[1], bytes, count, &transfer);
    close(input[1]);
    if (delivered) sent();
    uint8_t *reply = delivered ? receive_reply(job, output[0], &transfer) : NULL;
    close(output[0]);
    if (!spawned) return result;
    result.pid = sample.pid;
    result.receipt = disposition(&sample, &transfer, reply != NULL);
    if (result.receipt == Complete) {
        result.bytes = reply;
        result.count = Header + payload(reply);
    } else {
        free(reply);
    }
    return result;
}

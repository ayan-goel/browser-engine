#include "PageIO.h"
#include "PagePacket.h"

enum { Complete = 1, Refused = 4, Untrusted = 5 };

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

PageRun page_exchange(RenderJob job, const uint8_t *bytes, size_t count,
                      uint64_t deadline, int caller, void (^sent)(void),
                      PageStart launch, PageFinish finish) {
    PageRun result = {.receipt = Refused};
    Transfer transfer = {.deadline = deadline, .caller = caller};
    if (!launch || !finish || !sent || !bytes || !valid_call(job, count, deadline) ||
        !request_matches(job, bytes, count) || !reader(caller) || !active(&transfer))
        return result;

    int input[2], output[2];
    if (pipe(input)) return result;
    if (pipe(output)) {
        close(input[0]);
        close(input[1]);
        return result;
    }
    char *mode = job.mode == 1 ? "--page-sheets" : job.mode == 2 ? "--page-images" :
        job.mode == 3 ? "--page" : job.mode == Panned ? "--page-panned" :
        job.mode == Script ? "--page-script" : "--page-scaled";
    pid_t pid = active(&transfer) ? launch(&transfer, (PageEnds){input[0], output[1], output[0]}, mode) : 0;
    close(input[0]);
    close(output[1]);
    bool delivered = pid > 0 && send_packet(input[1], bytes, count, &transfer);
    close(input[1]);
#ifdef PAGE_PAINT_CHECK
    // The test client stops only after both counts arrive. Ordinary delivery
    // cannot trigger this notification, even on another operation.
    if (delivered && job.tab == 1 && job.document == 32 && job.request == 32 && job.mode == 3) {
        uint32_t proof[4];
        delivered = reader(output[0]) &&
                    collect_active(output[0], (uint8_t *)proof, sizeof proof, &transfer, false) &&
                    !memcmp(proof, "V4-paint", 8) &&
                    proof[2] >= 16 && proof[2] < proof[3] && proof[3] < 320 * 240;
        if (delivered) sent();
    }
#else
    if (delivered) sent();
#endif
    uint8_t *reply = delivered ? receive_reply(job, output[0], &transfer) : NULL;
    // INVARIANT: Hold the reply end until the child is gone. The worker
    // takes a hangup there as the loss of this process and exits by itself.
    if (pid > 0) {
        result.pid = pid;
        result.receipt = finish(&transfer, reply != NULL);
    }
    close(output[0]);
    if (pid < 0) return (PageRun){.receipt = Untrusted};
    if (!pid) return result;
    if (result.receipt == Complete) {
        result.bytes = reply;
        result.count = Header + payload(reply);
    } else {
        free(reply);
    }
    return result;
}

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
    char *mode = job.mode == 1 ? "--page-sheets" : job.mode == 2 ? "--page-images" : "--page";
    pid_t pid = active(&transfer) ? launch(input[0], output[1], mode) : 0;
    close(input[0]);
    close(output[1]);
    bool delivered = pid > 0 && send_packet(input[1], bytes, count, &transfer);
    close(input[1]);
    if (delivered) sent();
    uint8_t *reply = delivered ? receive_reply(job, output[0], &transfer) : NULL;
    close(output[0]);
    if (pid < 0) return (PageRun){.receipt = Untrusted};
    if (!pid) return result;
    result.pid = pid;
    result.receipt = finish(&transfer, reply != NULL);
    if (result.receipt == Complete) {
        result.bytes = reply;
        result.count = Header + payload(reply);
    } else {
        free(reply);
    }
    return result;
}

#include "owner.h"
#include "../owned-launch/launch.h"
#include <Security/Security.h>
#include <stdlib.h>

static bool observe(Child *child, char kind) {
    Event event;
    if (receive(child->output, &event, sizeof event, child->deadline) != FULL ||
        event.kind != kind || event.bytes || event.value) return false;
    size_t index = strlen(child->trace);
    if (index >= sizeof child->trace - 1) return false;
    child->trace[index] = event.kind;
    child->early = event.calls;
    child->reads = event.calls;
    child->received = event.bytes;
    return !event.calls;
}

static void finish_control(Child *child) {
    close(child->control);
    child->control = -1;
}

static bool release_page(Child *child, uint64_t until) {
    // INVARIANT: The only page byte is generated after approval. It is
    // absent from the executable, arguments, environment and control pipe.
    if (!observe(child, 'Y')) return false;
    unsigned char page;
    arc4random_buf(&page, sizeof page);
    if (now() >= until || !send_bytes(child->page, &page, 1)) return false;
    child->writes++;
    Event event;
    if (receive(child->output, &event, sizeof event, until) != FULL ||
        event.kind != 'P' || event.value != page) return false;
    child->reads = event.calls;
    child->received = event.bytes;
    return event.calls == 1 && event.bytes == 1;
}

static bool decide(Child *child, Trial trial, const Grant *grant) {
    if (!observe(child, 'G')) return false;
    if (trial == TIMEOUT) {
        // Keep the writer open so EOF cannot masquerade as expiry.
        return observe(child, 'T') && now() >= grant->until;
    }
    if (trial == RELEASE && check_guest(child->pid, ROLE, PIN) != errSecSuccess)
        return false;
    char decision = trial == REVOKE ? 'N' : 'Y';
    if (now() >= grant->until || !send_bytes(child->control, &decision, 1)) return false;
    if (trial == REPEAT && !send_bytes(child->control, grant, sizeof *grant)) return false;
    finish_control(child);
    if (trial == REPEAT) return observe(child, 'D');
    if (trial == REVOKE) return observe(child, 'R');
    return trial == RELEASE && release_page(child, grant->until);
}

static bool assign(Child *child, Trial trial, Grant grant) {
    Assignment job = { .operation = 100 + trial, .until = child->deadline };
    if (trial == TIMEOUT || trial == LATE) job.until = now() + 250 * ms;
    size_t header = trial == PARTIAL_JOB ? sizeof job - 1 : sizeof job;
    if (job.until > child->deadline || now() >= job.until ||
        !send_bytes(child->control, &job, header)) return false;
    if (trial == PARTIAL_JOB) {
        finish_control(child);
        return observe(child, 'D');
    }
    grant.operation = job.operation;
    grant.until = job.until;
    size_t size = sizeof grant;
    switch (trial) {
        case STALE: grant.operation--; break;
        case FOREIGN: grant.nonce[0] ^= 1; break;
        case MALFORMED: grant.tag[0] = '?'; break;
        case TRUNCATED: size--; break;
        case LATE:
            while (now() < job.until) usleep(1000);
            break;
        default: break;
    }
    uint64_t cutoff = trial == LATE ? child->deadline : job.until;
    if (now() >= cutoff || !send_bytes(child->control, &grant, size)) return false;
    if (trial == REPEAT || trial == REVOKE || trial == TIMEOUT || trial == RELEASE)
        return decide(child, trial, &grant);
    finish_control(child);
    return observe(child, trial == LATE ? 'L' : 'D');
}

bool exchange(Child *child, Trial trial) {
    Grant grant = { .tag = "admit-1" };
    if (!observe(child, 'H') ||
        receive(child->output, grant.nonce, sizeof grant.nonce, child->deadline) != FULL)
        return false;
    if (trial == EARLY) {
        finish_control(child);
        return observe(child, 'E');
    }

    // The challenge correlates this pipe session. Only a dynamic check
    // of our unreaped child against the sealed pins authenticates its image.
    const char *role = trial == WRONG_ROLE ? ROLE ".other" : ROLE;
    const char *pin = trial == WRONG_HASH ? OTHER_PIN : PIN;
    child->validation = check_guest(child->pid, role, pin);
    if (now() >= child->deadline) return false;
    if (trial == WRONG_ROLE || trial == WRONG_HASH) {
        finish_control(child);
        return child->validation == errSecCSReqFailed && observe(child, 'E');
    }
    return child->validation == errSecSuccess && assign(child, trial, grant);
}

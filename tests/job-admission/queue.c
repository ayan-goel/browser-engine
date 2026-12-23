/* Internal to the reviewed QuickJS translation unit. No JS property or
 * caller-provided pointer can select a runtime or change its ceiling. */
#define BE_SLOTS 1000u

uint32_t be_queue_state(JSContext *ctx, uint32_t query, uint32_t count)
{
    JSRuntime *rt = ctx->rt;
    struct list_head *link;
    uint32_t length = 0;

    switch (query) {
    case 0: return rt->be_jobs;
    case 1: return rt->be_timers;
    case 2: return rt->be_refused;
    case 3:
        /* The probe counts actual entries independently after each task.
         * Bound traversal even if the counter and list disagree. */
        list_for_each(link, &rt->job_list) {
            if (++length > BE_SLOTS)
                break;
        }
        return length;
    case 4:
        if (rt->be_refused || count > BE_SLOTS - rt->be_jobs)
            break;
        rt->be_timers = count;
        return 1;
    }
    rt->be_refused = true;
    return 0;
}

// Exercise the actual app header and link boundary. Use independent v4 bytes
// so a shared encoder mistake cannot make a bad reply look valid.
#include "Pages.h"
#include <assert.h>
#include <string.h>

static const PageOperation id = {11, 22, 33};
static const PageWindow window = {2, 1, 91};

static uint8_t frame[] = {
    [0]='B', 'E', 4, 6, [4]=11, [12]=22, [20]=33, [28]=46,
    [32]=2, 0, 1, 0, 91, 0, 0, 0, 128, 0, 0, 0,
    [44]=2, 0, 0xc3, 0xa9,
    [48]=1, 2, 3, 255, 4, 5, 6, 255,
    [56]=0, 0, 0, 0, 2, 0, 1, 0, 2, 0, '#', 'x',
    [68]=1, 0, 0, 0, 2, 0, 1, 0, 0, 0,
};
static uint8_t names[] = {
    [0]='B', 'E', 4, 4, [4]=11, [12]=22, [20]=33, [28]=8,
    [32]=2, 0, 'a', 'b', 2, 0, 'c', 'd',
};

static void reject_frame(const uint8_t *bytes, size_t count) {
    const PageFrame sentinel = {0}, *out = &sentinel;
    assert(page_frame_read(id, window, bytes, count, &out) == PageInvalid);
    assert(!out);
}

static void reject_names(const uint8_t *bytes, size_t count) {
    const PageNames sentinel = {0}, *out = &sentinel;
    assert(page_names_read(id, PageScanSheets, bytes, count, &out) == PageInvalid);
    assert(!out);
}

static void horizontal(void) {
    uint8_t shifted[sizeof frame + 8] = {0};
    memcpy(shifted, frame, 40);
    shifted[3] = 11;
    shifted[28] += 8;
    shifted[40] = 20;
    shifted[44] = 15;
    memcpy(shifted + 48, frame + 40, sizeof frame - 40);
    const PageFrame *out = NULL;
    assert(page_reply_limit(PageRasterPanned, window) == page_reply_limit(PageRaster, window));
    assert(page_panned_read(id, window, 20, shifted, sizeof shifted, &out) == PageAccepted);
    assert(out && out->hit_count == 2 && out->content_height == 128);
    page_frame_free(out);
    assert(page_panned_read(id, window, 19, shifted, sizeof shifted, &out) == PageInvalid && !out);
    assert(page_panned_read(id, window, 0, frame, sizeof frame, &out) == PageInvalid && !out);
    reject_frame(shifted, sizeof shifted);
}

static void ownership(void) {
    const PageFrame *f = NULL;
    assert(page_frame_read(id, window, frame, sizeof frame, &f) == PageAccepted);
    assert(f && f->window.width == 2 && f->window.height == 1 && f->window.offset == 91);
    assert(f->content_height == 128 && f->hit_count == 2 && f->rgba_count == 8);
    assert(f->hits[0].left == 0 && f->hits[0].top == 0 && f->hits[0].right == 2);
    assert(f->hits[0].bottom == 1 && f->hits[1].left == 1 && !f->hits[1].target);
    memset(frame, 0, sizeof frame);
    assert(!strcmp(f->title, "\xc3\xa9") && !strcmp(f->hits[0].target, "#x"));
    assert(!memcmp(f->rgba, (uint8_t[]){1,2,3,255,4,5,6,255}, 8));
    page_frame_free(f);
    const PageNames *list = NULL;
    assert(page_names_read(id, PageScanSheets, names, sizeof names, &list) == PageAccepted);
    memset(names, 0, sizeof names);
    assert(list && list->count == 2);
    assert(!strcmp(list->names[0], "ab") && !strcmp(list->names[1], "cd"));
    page_names_free(list);
}

static void failures(void) {
    uint8_t reply[33] = {'B','E',4,7,[4]=11,[12]=22,[20]=33};
    for (int tag = 7; tag <= 8; ++tag) {
        reply[3] = tag;
        int status = tag == 7 ? PageDocumentFailed : PageLayoutFailed;
        const PageFrame f = {0}, *out = &f;
        const PageNames n = {0}, *list = &n;
        assert(page_frame_read(id, window, reply, 32, &out) == status && !out);
        assert(page_names_read(id, PageScanImages, reply, 32, &list) == status && !list);
        reject_frame(reply, 33);
        reject_names(reply, 33);
        reply[28] = 1;
        reject_frame(reply, 33);
        reject_names(reply, 33);
        reply[28] = 0;
    }
    reply[3] = 5;
    const PageNames *list = NULL;
    assert(page_names_read(id, PageScanImages, reply, 32, &list) == PageAccepted);
    assert(list && !list->count);
    page_names_free(list);
}

static void malformed(void) {
    for (size_t i = 0; i < sizeof frame; ++i) reject_frame(frame, i);
    for (size_t i = 0; i < sizeof names; ++i) reject_names(names, i);
    uint8_t extra[sizeof frame + 1] = {0};
    memcpy(extra, frame, sizeof frame);
    reject_frame(extra, sizeof extra);
    memcpy(extra, names, sizeof names);
    reject_names(extra, sizeof names + 1);
    // Magic, role, IDs, length, dimensions, offset, extent, title, both
    // alphas, rectangle edges, encoded target length and target syntax.
    const uint8_t fields[] = {0, 1, 2, 3, 4, 12, 20, 28, 31, 32, 34, 36,
                              39, 43, 44, 45, 46, 47, 51, 55, 56, 58,
                              60, 62, 64, 66, 67, 68, 70, 72, 74, 76};
    for (size_t i = 0; i < sizeof fields; ++i) {
        frame[fields[i]] ^= 255;
        reject_frame(frame, sizeof frame);
        frame[fields[i]] ^= 255;
    }
    for (size_t i = 0; i < sizeof names; ++i) {
        names[i] ^= 255;
        reject_names(names, sizeof names);
        names[i] ^= 255;
    }
    memcpy(extra, names, sizeof names);
    memcpy(extra + 38, extra + 34, 2);
    reject_names(extra, sizeof names);
    // A public page may name another host, but never with a space in front.
    extra[34] = ' ';
    extra[35] = '/';
    reject_names(extra, sizeof names);
    memcpy(extra, frame, sizeof frame);
    extra[46] = 0;
    extra[47] = 'a';
    reject_frame(extra, sizeof frame);
    extra[46] = 'a';
    extra[66] = ':';
    reject_frame(extra, sizeof frame);
}

static void bounds(void) {
    assert(page_reply_limit(PageRaster, window) == 32 + 14 + 512 + 8 + 524288);
    assert(page_reply_limit(PageScanImages, window) == 32 + 128 * 2050);
    assert(page_reply_limit(PageScanSheets, window) == 32 + 128 * 2050);
    assert(!page_reply_limit(4, window));
    assert(!page_reply_limit(1, (PageWindow){2, 0, 0}));
    assert(!page_reply_limit(2, (PageWindow){2049, 1, 0}));
    assert(!page_reply_limit(3, (PageWindow){1, 1, 1048577}));
    assert(page_reply_limit(3, (PageWindow){2048, 2048, 1048576}) == 17302062);
    reject_frame(NULL, sizeof frame);
    reject_names(NULL, sizeof names);
    reject_frame(frame, SIZE_MAX);
    reject_names(names, SIZE_MAX);
    const PageNames *list = NULL;
    for (int mode = 0; mode <= 4; ++mode) {
        if (mode != PageScanSheets)
            assert(page_names_read(id, mode, names, sizeof names, &list) == PageInvalid && !list);
    }
    assert(page_frame_read(id, window, frame, sizeof frame, NULL) == PageInvalid);
    assert(page_names_read(id, 1, names, sizeof names, NULL) == PageInvalid);
    const PageFrame *out = NULL;
    PageOperation zero = {0, 22, 33};
    assert(page_frame_read(zero, window, frame, sizeof frame, &out) == PageInvalid && !out);
    assert(page_names_read(zero, 1, names, sizeof names, &list) == PageInvalid && !list);
    page_frame_free(NULL);
    page_names_free(NULL);
}

int main(void) {
    bounds();
    failures();
    malformed();
    horizontal();
    ownership();
}

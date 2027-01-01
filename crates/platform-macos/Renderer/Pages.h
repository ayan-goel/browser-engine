#pragma once
#include <stddef.h>
#include <stdint.h>

// Rust validates every renderer reply before Swift can use one byte of it.
// The caller supplies the operation, role and window from its own records,
// never from the reply. No call retains or changes the input buffer.
typedef struct { uint64_t tab, document, operation; } PageOperation;
typedef struct { uint16_t width, height; uint32_t offset; } PageWindow;

// Frame coordinates with exclusive right and bottom edges. A null target
// marks foreground that blocks the links beneath it.
typedef struct { uint16_t left, top, right, bottom; const char *target; } PageHit;

typedef struct {
    PageWindow window;
    uint32_t content_height;
    const char *title;
    const uint8_t *rgba;
    size_t rgba_count;
    const PageHit *hits;
    size_t hit_count;
} PageFrame;

typedef struct { const char *const *names; size_t count; } PageNames;

// The mode of a call and the tag of its request share one numbering.
// A scaled raster has one more byte that says how densely to draw.
enum { PageScanSheets = 1, PageScanImages = 2, PageRaster = 3, PageRasterScaled = 9, PageRasterPanned = 10, PageScripts = 12 };
enum { PageAccepted = 0, PageInvalid = 1, PageDocumentFailed = 2, PageLayoutFailed = 3 };

// The largest valid reply for this call including its header. Zero marks an
// unknown mode or window. Never size a buffer from a count above this.
size_t page_reply_limit(uint32_t mode, PageWindow window);

// Write the result only for PageAccepted and clear it otherwise. Strings and
// arrays belong to the result and stay valid until its single free call.
int32_t page_frame_read(PageOperation id, PageWindow window, const uint8_t *bytes,
                        size_t count, const PageFrame **frame);
int32_t page_panned_read(PageOperation id, PageWindow window, uint32_t left,
                         const uint8_t *bytes, size_t count, const PageFrame **frame);
int32_t page_names_read(PageOperation id, uint32_t mode, const uint8_t *bytes,
                        size_t count, const PageNames **names);
// Accepted or invalid. The session decodes the same bytes again.
int32_t page_script_check(PageOperation id, const uint8_t *bytes, size_t count);
void page_frame_free(const PageFrame *frame);
void page_names_free(const PageNames *names);

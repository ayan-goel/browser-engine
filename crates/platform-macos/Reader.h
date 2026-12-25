#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include "Profile.h"

typedef struct { double x, y, width, height; } ReaderBounds;
typedef struct {
    const char *text;
    ReaderBounds bounds;
    size_t link;
    // ABI 5 marks text that a style rule supplied. The document lacks it.
    bool generated;
} ReaderRow;
typedef struct {
    ReaderBounds visible;
    size_t run, link;
    // ABI 4 preserves document geometry and corrects the ordinary scroll
    // and measured glyph advance for each individual display item.
    double shift_y, stretch;
} ReaderFragment;

// All optional indices in a snapshot are one-based. Zero denotes absence.
// Arrays and UTF-8 strings remain valid until reader_release, independent of the view.
typedef struct {
    uint32_t version;
    uint64_t generation;
    const char *url, *title, *error;
    double scroll, zoom, height;
    size_t focus;
    const char *const *links;
    size_t link_count;
    const ReaderRow *rows;
    size_t run_count;
    const ReaderFragment *items;
    size_t item_count;
    bool can_back, can_forward;
    const char *pending, *failed_address;
    uint64_t retry;
} ReaderHeader;

// A view owns one opaque handle. Call exclusively on the main thread.
void *reader_new(void);
void reader_free(void *reader);
const ReaderHeader *reader_event(void *reader, const char *action, double a, double b);
void reader_release(const ReaderHeader *frame);
double reader_prefix(const void *reader, uint64_t generation, size_t run, size_t units);

// Dispatch returns a job once per replacement. The worker exclusively owns
// it during preparation and never touches the session. On the main thread,
// deliver once after preparation or deliver unstarted to report refusal.
// False means obsolete. Release each non-null frame and free every job,
// including discarded results, after the last call using it.
typedef struct ReaderJob ReaderJob;
ReaderJob *reader_dispatch(void *reader);
void reader_prepare(ReaderJob *job);
bool reader_deliver(void *reader, ReaderJob *job, const ReaderHeader **frame);
void reader_job_free(ReaderJob *job);

// Borrow width * height * 4 bytes only until the next event, delivery, render or free.
// A stale generation, unsupported viewport or rendering error returns NULL.
const uint8_t *reader_pixels(void *reader, uint64_t generation, size_t width, size_t height, double scale);

// A small picture of a page. Creation copies the finished layout on the main
// thread and reads nothing. Paint once on one worker, join it, then borrow
// the pixels until sketch_free. Creation returns NULL for a stale generation,
// a page too large to copy, or more than 1,048,576 pixels.
typedef struct Sketch Sketch;
typedef struct {
    const uint8_t *pixels;
    size_t width, height;
    double page_width, page_height, top; // CSS pixels.
} SketchPicture;
typedef struct { double row; uint64_t characters; } SketchPlace;
Sketch *reader_sketch(const void *reader, uint64_t generation, size_t width, size_t height, double top);
// Lay out bundled page 1, 2 or 3 at a width in CSS pixels, with no request.
Sketch *sketch_bundled(uint32_t page, double page_width, size_t width, size_t height);
void sketch_paint(Sketch *sketch);
bool sketch_picture(const Sketch *sketch, SketchPicture *picture);
SketchPlace sketch_place(const Sketch *sketch, double y);
void sketch_free(Sketch *sketch);

#ifdef NAVIGATION_PROBE
// Test build only. Borrow the returned job on the owner thread. A null
// frame rejects the reply. Release any frame and queue any new job once.
typedef struct { size_t requests, commits; } ReaderCounts;
ReaderCounts reader_probe_counts(const void *reader);
const ReaderHeader *reader_probe_reply(void *reader, const ReaderJob *job,
                                       uint8_t code, ReaderJob **next);
#endif

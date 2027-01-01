#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// One tab from trusted intent to a committed page. Rust decides the order.
// The shell carries out effects and reports what happened. Call each session
// from one thread. After every accepted call, take effects with session_next
// until it returns false and carry them out in that order.

// Operation numbers for one launcher connection. Create it with the
// connection and give it to every session that renders there. Issue renderer
// calls from all of those sessions in the order their effects were taken.
void *session_launcher_new(uint64_t last);
uint64_t session_launcher_next(const void *launcher);
void session_launcher_free(void *launcher);

// Axes are 1 to 2048 page pixels. Null reports an invalid argument. Close
// the session and take its effects before freeing it.
void *session_new(uint64_t tab, uint16_t width, uint16_t height, const void *launcher);
void session_free(void *session);

// SessionBusy means effects are waiting and the event was not applied.
// An event for retired work is accepted and has no effects.
enum { SessionAccepted = 0, SessionBusy = 1, SessionInvalid = 2 };

enum {
    SessionBack = 1,
    SessionForward = 2,
    SessionReload = 3,
    SessionRetry = 4, // Value is the retry number from a failure.
    SessionStop = 5,
    SessionClose = 6,
};
int32_t session_navigate(void *session, const uint8_t *text, size_t length);
int32_t session_command(void *session, uint32_t command, uint64_t value);
int32_t session_resize(void *session, uint16_t width, uint16_t height);
// The same with a density of 5 to 60 tenths of a frame pixel per CSS pixel.
// Axes are frame pixels, 1 to 2048, and CSS pixels must fit there too. The
// page keeps its place. Scroll offsets, extents and history follow the last
// view set here. A frame narrower than that view was drawn less densely,
// because the page did not fit the renderer's limits.
int32_t session_view(void *session, uint16_t width, uint16_t height, uint8_t tenths);
// Say that this package has a script worker. Off until then, and a page
// keeps the document that its server sent.
int32_t session_run_scripts(void *session, bool on);
int32_t session_scroll(void *session, uint64_t document, uint32_t offset);
int32_t session_pan(void *session, uint64_t document, int32_t delta, uint32_t offset);
// The frame's document and operation, and a point in that frame.
int32_t session_activate(void *session, uint64_t document, uint64_t operation,
                         uint16_t x, uint16_t y);

// A fresh click may reveal one complete UTF-8 origin, without a terminator.
// The caller owns the buffer. Zero leaves it untouched. The submit call
// checks the same hit again and reads at most 512 UTF-8 bytes.
size_t session_recipient(const void *session, uint64_t document, uint64_t operation,
                         uint16_t x, uint16_t y, uint8_t *out, size_t capacity);
int32_t session_search(void *session, uint64_t document, uint64_t operation,
                       uint16_t x, uint16_t y, const uint8_t *text, size_t length);

enum {
    BrokerLoaded = 0,
    BrokerDenied = 1,
    BrokerDNS = 2,
    BrokerTransport = 3,
    BrokerProtocol = 4,
    BrokerCertificate = 5,
    BrokerStatus = 6,
    BrokerPolicy = 7,
    BrokerLimit = 8,
    BrokerTimeout = 9,
    BrokerLost = 10,
};
enum { MediaHTML = 1, MediaCSS = 2, MediaPNG = 3, MediaJPEG = 4, MediaGIF = 5,
       MediaScript = 8, MediaJSON = 9, MediaText = 10 };
typedef struct {
    uint64_t document, operation;
    uint32_t status;
    uint16_t http_status, media;
    const uint8_t *url;
    size_t url_length;
    const uint8_t *body;
    size_t body_length;
    // Required on HTML success. Bits 0 and 1 block style elements and
    // attributes respectively. Bit 5 lets
    // inline scripts run and bit 6 permits site search. Other receipts require zero.
    uint8_t style_blocks;
} SessionReceipt;
// Keep every nonnull buffer readable for its full length through the call.
// Only a current broker success can copy buffers. Queued effects take
// priority over stale receipt acceptance. Use the canonical fragment-free
// URL, expected media and zero http_status for success. Failures have
// zero lengths, media and mask. Only BrokerStatus carries an HTTP code
// (201 through 599 except 301, 302, 303, 307 and 308). DNS is open-only.
int32_t session_broker(void *session, const SessionReceipt *receipt);

// Pass the complete reply with RenderComplete and no bytes otherwise.
enum { RenderComplete = 0, RenderFailed = 1, RenderTimeout = 2, RenderUnavailable = 3 };
int32_t session_render(void *session, uint64_t document, uint64_t operation,
                       uint32_t status, const uint8_t *reply, size_t length);

enum {
    EffectOpen = 1,     // Text is the URL for the broker.
    EffectScan = 2,     // Data is the request, for the script worker in mode 12.
    EffectFetch = 3,    // Text is the reference, with a role. Further lines
                        // name parts that follow. Pass the whole text on.
    EffectRaster = 4,   // Data is the renderer request.
    EffectCommit = 5,   // Text is the address, data the first frame's RGBA.
    EffectShow = 6,     // Data is another frame's RGBA.
    EffectDiscard = 7,  // Release that frame.
    EffectMove = 8,     // Text is the address within the same document.
    EffectOmit = 9,     // Text is the reference that was left out.
    EffectCancel = 10,  // Stop both services and release the document.
    EffectFail = 11,    // Text is the origin and path, or empty.
};
enum {
    ReasonAddress = 1,
    ReasonDNS = 2,
    ReasonConnection = 3,
    ReasonCertificate = 4,
    ReasonStatus = 5,
    ReasonUnsupported = 6,
    ReasonTooLarge = 7,
    ReasonRenderer = 8,
    ReasonTimeout = 9,
    ReasonUnavailable = 10,
};
enum { RoleStyle = 1, RoleImage = 2, RoleScript = 3, RoleCode = 4, RoleData = 5 };

// Fields that an effect does not use are zero. The history flags describe
// the tab after the event, so they are valid on every effect.
typedef struct {
    uint64_t document, operation, retry;
    uint32_t kind, reason, offset, scroll, content_height;
    uint32_t text_length, title_length, data_length;
    uint16_t width, height, http_status;
    uint8_t role, mode;
    bool can_go_back, can_go_forward;
    uint32_t left;
} SessionEffect;
bool session_next(void *session, SessionEffect *effect);

// Copy until the next effect or accepted event, including a stale reply.
// SessionBusy preserves the copy. Returns its length, or zero without
// writing when it is empty or larger than the capacity.
enum { SessionText = 1, SessionTitle = 2, SessionData = 3 };
size_t session_copy(const void *session, uint32_t part, uint8_t *output, size_t capacity);

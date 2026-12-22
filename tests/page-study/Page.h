#include "../../crates/platform-macos/Reader.h"
#include <stddef.h>
#include <stdint.h>

typedef struct Page Page;
Page *page_new(void);
void page_free(Page *page);
// Positive results select a broker fixture. Negative results select one
// renderer phase. Zero commits the page and INT32_MIN retires a failed run.
int32_t page_step(Page *page, int32_t action, int32_t status,
                  const uint8_t *url, size_t size, const uint8_t *body, size_t count);
size_t page_packet(const Page *page, uint8_t *output, size_t capacity);

typedef struct {
    const uint8_t *url;
    size_t url_len;
    const uint8_t *rgba;
    size_t rgba_len;
    uint16_t width;
    uint16_t height;
    uint16_t painted_bottom;
    uint16_t link_top;
    uint16_t link_bottom;
} PageDisplay;

// Copy both slices before advancing or dropping this page.
_Bool page_display(const Page *page, PageDisplay *output);

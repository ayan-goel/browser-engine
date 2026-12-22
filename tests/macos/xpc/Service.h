#pragma once
#include <stdint.h>
#include <stddef.h>

// Synchronous borrows, no storage retained across requests.
size_t render_fixture(uint64_t id, const uint8_t *data, size_t count, uint8_t *out, size_t capacity);

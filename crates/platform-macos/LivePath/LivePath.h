#pragma once
// The trial app of ADR 244 keeps both ABIs in one Rust archive.
#include "../Reader.h"
#include "../Pages/PagesBridge.h"

// Judge one submitted address as the bundled reader does, against its home
// page. Remote means a public HTTPS document. The canonical address is then
// copied to the output, and used receives its length. Everything else stays
// with the bundled reader, which opens its own pages and refuses the rest.
enum { AddressBundled = 0, AddressRemote = 1 };
int32_t live_classify(const uint8_t *text, size_t length, uint8_t *output,
                      size_t capacity, size_t *used);

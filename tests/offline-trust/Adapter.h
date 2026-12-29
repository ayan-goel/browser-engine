#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

bool adapter_controls(const uint8_t *leaf, size_t leaf_len,
                      const uint8_t *issuer, size_t issuer_len,
                      const uint8_t *root, size_t root_len);

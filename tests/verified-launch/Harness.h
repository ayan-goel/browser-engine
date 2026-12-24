#pragma once
#include "../../crates/platform-macos/Renderer/Launcher/PageChild.h"
#include "../../crates/platform-macos/Renderer/Pages.h"

// Rust half of the study. It owns the real broker pool and prints receipts.
int32_t broker_study(const char *mode, const char *folder);

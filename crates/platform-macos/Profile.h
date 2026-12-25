#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

// Only the trusted shell supplies mode, an existing private directory,
// successful ordinary visits and explicitly confirmed bookmark intent.
#define PROFILE_NORMAL 1u
#define PROFILE_PRIVATE 2u
#define PROFILE_READ 0u
#define PROFILE_HISTORY_ON 1u
#define PROFILE_HISTORY_OFF 2u
#define PROFILE_VISIT 3u
#define PROFILE_CONFIRM 4u
#define PROFILE_RENAME 5u
#define PROFILE_REMOVE 6u
#define PROFILE_RESTORE_ON 7u
#define PROFILE_RESTORE_OFF 8u
#define PROFILE_TABS 9u
#define PROFILE_CLEAR_HISTORY 10u
#define PROFILE_CLEAR_PREFERENCES 11u
#define PROFILE_SEARCH 12u
#define PROFILE_REMOVE_VISIT 13u
#define PROFILE_POSITION 14u // Key, then thousandths of the page height.

typedef struct {
    const uint8_t *data;
    size_t length;
} ProfileBytes;

typedef struct {
    uint32_t version, mode, action;
    uint64_t expected;
    ProfileBytes directory;
    const ProfileBytes *fields;
    size_t count;
} ProfileRequest;

typedef struct {
    uint32_t kind; // 1 visit, 2 bookmark, 3 lazy tab.
    ProfileBytes key, label;
    int32_t position; // 0 to 1000 for a visit, or -1 without one.
} ProfileRow;

// Reply version 2 adds the position to each row.
typedef struct {
    uint32_t version, status;
    uint64_t revision;
    bool recording, restoring;
    const ProfileRow *rows;
    size_t count;
} ProfileReply;

// Borrow valid input arrays and byte spans only until this blocking call
// returns. Copy rows before releasing the reply once, including on failure.
const ProfileReply *profile_run(const ProfileRequest *request);
void profile_release(const ProfileReply *reply);

// Synchronously borrow the idle reader and exact key on the main thread.
// Only a current snapshot with no matching navigation entry may survive.
bool profile_can_keep_closed(const void *reader, uint64_t generation, ProfileBytes key);

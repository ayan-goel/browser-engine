#pragma once
#include <stdbool.h>

typedef double (*ReaderMeasure)(const char *text, double size, bool bold, bool italic, bool mono);

// Each view owns one handle. Use synchronously on the main thread and never
// reenter a handle from its measurement callback.
void *reader_new(void);
void reader_free(void *reader);

// Borrowed strings are valid only during the call. Release each non-null
// snapshot through Rust so the allocating runtime also owns deallocation.
char *reader_event(void *reader, const char *action, double a, double b, ReaderMeasure measure);
void reader_release(char *snapshot);

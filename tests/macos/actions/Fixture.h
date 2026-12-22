#include <stdbool.h>
#include <stdint.h>

typedef struct Fixture Fixture;
typedef struct {
    uint32_t request;
    uint32_t count;
    char status[24];
    char origin[32];
    char mode[12];
    char detail[32];
} Receipt;

// The callback borrows a single main-thread owner for this run only.
void fixture_run(void (*run)(Fixture *));
Receipt fixture_step(Fixture *, bool private_window, uint32_t request, const char *event);

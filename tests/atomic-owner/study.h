#ifndef ATOMIC_OWNER_STUDY_H
#define ATOMIC_OWNER_STUDY_H

typedef enum { FULL, STOP, RESISTANT } Mode;

_Noreturn void draw_tile(Mode mode, int reader, int writer);

#endif

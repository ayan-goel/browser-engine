#include <unistd.h>

int main(void) {
    // The first action of either fixture identifies entry independently of exit status.
    return write(STDOUT_FILENO, MARKER, 1) == 1 ? 0 : 1;
}

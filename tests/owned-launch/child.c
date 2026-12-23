#include <signal.h>
#include <unistd.h>

int main(void) {
    // Write before reading anything so a denied launch cannot hide entry
    // behind a blocked request. The alarm bounds a lost parent after entry.
    if (write(STDOUT_FILENO, MARKER, 1) != 1) return 1;
    if (signal(SIGALRM, SIG_DFL) == SIG_ERR) return 1;
    alarm(5);
    char command;
    if (read(STDIN_FILENO, &command, 1) != 1) return 2;
    if (command != 'H' && command != 'T' && command != 'I') return 3;

    // Readiness must follow signal setup or a fast parent could terminate
    // the resistant control before it starts ignoring SIGTERM.
    if (signal(SIGTERM, command == 'I' ? SIG_IGN : SIG_DFL) == SIG_ERR) return 4;
    if (write(STDOUT_FILENO, "R", 1) != 1) return 5;
    if (command == 'H') return 0;
    for (;;) pause();
}

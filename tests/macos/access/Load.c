// Run the shared probe inside a process that was not built with it.
void access_begin(void);
void access_finish(void);

__attribute__((constructor)) static void begin(void) { access_begin(); }
__attribute__((destructor)) static void finish(void) { access_finish(); }

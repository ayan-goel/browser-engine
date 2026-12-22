#include "../../../crates/platform-macos/Reader.h"

// Test build only. Use every tab function on the main thread.
typedef struct ScriptTab ScriptTab;
typedef struct ScriptEvent ScriptEvent;
typedef void (*ScriptWake)(const void *context, ScriptEvent *event);

ScriptTab *script_tab_new(const char *worker);
void script_tab_free(ScriptTab *tab);
void script_tab_open(ScriptTab *tab, const char *name, const void *context, ScriptWake wake);
void script_tab_retire(ScriptTab *tab);
bool script_tab_send(ScriptTab *tab, bool turn);
bool script_tab_deliver(ScriptTab *tab, ScriptEvent *event);
uint8_t script_event_kind(const ScriptEvent *event);
uint32_t script_tab_document(const ScriptTab *tab);
size_t script_tab_commits(const ScriptTab *tab);
uint8_t script_tab_submissions(const ScriptTab *tab);
const uint8_t *script_tab_pixels(const ScriptTab *tab);

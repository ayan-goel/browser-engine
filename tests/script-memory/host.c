// Run one synthetic script on the vendored engine under AddressSanitizer.
// No page, file or network binding exists here. The only host function asks
// for a garbage collection, so a freed object is really gone.
#include "quickjs.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static JSValue collect(JSContext *ctx, JSValueConst self, int argc, JSValueConst *argv) {
    (void)self, (void)argc, (void)argv;
    JS_RunGC(JS_GetRuntime(ctx));
    return JS_UNDEFINED;
}

int main(int argc, char **argv) {
    static char source[1 << 16];
    if (argc != 2) return 2;
    size_t length = fread(source, 1, sizeof source - 1, stdin);
    JSRuntime *rt = JS_NewRuntime();
    if (!rt) return 2;
    // Match the page worker's budget. ASan frames are larger, so give the
    // stack more room than the worker does.
    JS_SetMemoryLimit(rt, 64u << 20);
    JS_SetMaxStackSize(rt, 4u << 20);
    JSContext *ctx = JS_NewContext(rt);
    if (!ctx) return 2;
    JSValue global = JS_GetGlobalObject(ctx);
    JS_SetPropertyStr(ctx, global, "collect", JS_NewCFunction(ctx, collect, "collect", 0));
    int status = 0;
    JSValue value = JS_Eval(ctx, source, length, argv[1], JS_EVAL_TYPE_GLOBAL);
    if (JS_IsException(value)) {
        JSValue error = JS_GetException(ctx);
        const char *text = JS_ToCString(ctx, error);
        printf("threw %s\n", text ? text : "?");
        JS_FreeCString(ctx, text);
        JS_FreeValue(ctx, error);
        status = 3;
    }
    JS_FreeValue(ctx, value);
    JSContext *owner;
    int left = 10000, ran = 0;
    while (left-- && (ran = JS_ExecutePendingJob(rt, &owner)) > 0) {}
    if (ran != 0) status = 4;
    JSValue result = JS_GetPropertyStr(ctx, global, "result");
    const char *text = JS_ToCString(ctx, result);
    printf("%s\n", text ? text : "?");
    JS_FreeCString(ctx, text);
    JS_FreeValue(ctx, result);
    JS_FreeValue(ctx, global);
    JS_FreeContext(ctx);
    // This asserts that no object outlives the runtime, so a reference that
    // a script leaked aborts here instead of passing unnoticed.
    JS_FreeRuntime(rt);
    return status;
}

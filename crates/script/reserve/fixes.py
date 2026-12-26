"""Close known gaps in the vendored VM snapshot, upstream commit 70aaed7.

RUSTSEC-2026-0709 is fixed in that snapshot. These four later upstream fixes
are not in it. Three leak a reference without using heap, so a loop could
wrap a 32-bit count within the CPU limit and free a live object. Drop each
one when a release contains it. The exact anchors then fail this build.
"""

QUICKJS = "vendor/rquickjs-sys/quickjs/quickjs.c"


def install(change):
    # c4336a8: the setter forgot the value it replaced.
    change(QUICKJS, "    ctx->error_stack_trace_limit = js_dup(value);\n",
           "    JS_FreeValue(ctx, ctx->error_stack_trace_limit);\n"
           "    ctx->error_stack_trace_limit = js_dup(value);\n")
    # 07e30aa: a value that is not callable was kept on every stack trace.
    change(QUICKJS, """        prepare = js_dup(ctx->error_prepare_stack);
        has_prepare = JS_IsFunction(ctx, prepare);
""", """        has_prepare = JS_IsFunction(ctx, ctx->error_prepare_stack);
        if (has_prepare)
            prepare = js_dup(ctx->error_prepare_stack);
""")
    # 0ee846d: the converted string was kept after a failed allocation.
    change(QUICKJS, """    return (const char *)str8(str_new);
fail:
    if (plen)
""", """    return (const char *)str8(str_new);
fail:
    JS_FreeValue(ctx, val);
    if (plen)
""")
    # af108c8: resolving can run page code that calls next(). Stay in the
    # executing state until it returns, or the generator runs twice.
    change(QUICKJS, """                    if (func_ret_code == FUNC_RET_YIELD_STAR)
                        s->state = JS_ASYNC_GENERATOR_STATE_SUSPENDED_YIELD_STAR;
                    else
                        s->state = JS_ASYNC_GENERATOR_STATE_SUSPENDED_YIELD;
                    js_async_generator_resolve(ctx, s, value, false);
                    JS_FreeValue(ctx, value);
""", """                    js_async_generator_resolve(ctx, s, value, false);
                    JS_FreeValue(ctx, value);
                    if (func_ret_code == FUNC_RET_YIELD_STAR)
                        s->state = JS_ASYNC_GENERATOR_STATE_SUSPENDED_YIELD_STAR;
                    else
                        s->state = JS_ASYNC_GENERATOR_STATE_SUSPENDED_YIELD;
""")
    # INVARIANT: every direct and indirect eval and every Function
    # constructor compiles through here. The host uses JS_EvalThis2. Pages
    # therefore cannot reach the parser again after their own scripts.
    change(QUICKJS, """    if (!JS_IsString(val))
        return js_dup(val);
    str = JS_ToCStringLen(ctx, &len, val);
""", """    if (!JS_IsString(val))
        return js_dup(val);
    if (true) /* local browser: no code from strings */
        return JS_ThrowTypeError(ctx, "code from strings is off");
    str = JS_ToCStringLen(ctx, &len, val);
""")

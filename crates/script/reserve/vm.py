"""Reserve VM jobs in private copies of two pinned archives, never the Cargo source tree."""
import os
from pathlib import Path
import sys
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tests/audit-scope"))
from sources import archive_files

VERSION = "0.15.0"
PINS = {
    "rquickjs-sys": "a0204d8d85764c3e52c58764a91cfcd962d4f3eeb7cba6f37f570e86d4c3a940",
    "rquickjs-core": "4e1d41096cc0f517c0549e590c4aeca7ddde905b5e8db4a30b184210378f5bc5",
}


def change(path, old, new):
    file = Path(path)
    text = file.read_text()
    if text.count(old) != 1:
        raise ValueError(f"unexpected source in {path}")
    file.write_text(text.replace(old, new))


def dependencies():
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    cache = cache / "registry/cache/index.crates.io-1949cf8c6b5b557f"
    lock = Path("Cargo.lock")
    original = tomllib.loads(lock.read_text())["package"]
    for name, digest in PINS.items():
        package = f"{name}-{VERSION}"
        files = archive_files(cache / (package + ".crate"), package, digest)
        dest = Path("vendor", name)
        dest.mkdir(parents=True)
        for path, data in files.items():
            out = dest / path
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
        # Path overrides have no registry fields. Keep the version and
        # dependency graph identical, then require a locked Cargo build.
        change(lock, 'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
               f'checksum = "{digest}"\n', "")
        [entry] = [p for p in original if p["name"] == name]
        if entry.pop("checksum") != digest or entry["version"] != VERSION:
            raise ValueError("wrong dependency")
        entry.pop("source")
    if tomllib.loads(lock.read_text())["package"] != original:
        raise ValueError("lock graph drift")
    with Path("Cargo.toml").open("a") as manifest:
        print("\n[patch.crates-io]", file=manifest)
        for name in PINS:
            print(f'{name} = {{ path = "vendor/{name}" }}', file=manifest)


def install_vm():
    path = "vendor/rquickjs-sys/quickjs/quickjs.c"
    change(path, "    struct list_head job_list; /* list of JSJobEntry.link */",
           """    struct list_head job_list; /* list of JSJobEntry.link */
    /* JS_NewRuntime3 zeroes these fields before initializing job_list. */
    uint32_t be_jobs, be_timers;
    uint8_t be_refused; /* BE_OPEN until the first terminal refusal */""")
    # The runtime and poll precede the queue code in this translation unit.
    change(path, "struct JSRuntime {", """enum { BE_OPEN, BE_FULL, BE_HEAP };

struct JSRuntime {""")
    change(path, """    ctx->interrupt_counter = JS_INTERRUPT_COUNTER_INIT;
    if (rt->interrupt_handler) {""", """    if (rt->be_refused != BE_OPEN) {
        /* Rearm on every poll. No later callback in this job may run on. */
        ctx->interrupt_counter = 1;
        JS_ThrowInterrupted(ctx);
        return -1;
    }
    ctx->interrupt_counter = JS_INTERRUPT_COUNTER_INIT;
    if (rt->interrupt_handler) {""")
    start = "int JS_EnqueueJob(JSContext *ctx,"
    change(path, start, (HERE / "queue.c").read_text() + "\n" + start)
    change(path, """    e = js_malloc(ctx, sizeof(*e) + argc * sizeof(JSValue));
    if (!e)
        return -1;""", """    /* Reserve before allocation. A reentrant allocation must see
       the outstanding reservation. Never publish a failed entry. */
    if (rt->be_refused != BE_OPEN || rt->be_jobs >= BE_SLOTS - rt->be_timers) {
        be_refuse(ctx, BE_FULL);
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    rt->be_jobs++;
    e = js_malloc(ctx, sizeof(*e) + argc * sizeof(JSValue));
    if (!e) {
        /* Fulfillment drops its reaction on this path and still returns
           success. Losing a job is as terminal as refusing its slot. */
        rt->be_jobs--;
        be_refuse(ctx, BE_HEAP);
        return -1;
    }""")
    change(path, """    list_del(&e->link);
    ctx = e->ctx;
    res = e->job_func""", """    ctx = e->ctx;
    /* Some internal callers do not propagate enqueue errors. A caught
       exception cannot authorize draining this terminal runtime. */
    if (rt->be_refused != BE_OPEN || rt->be_jobs == 0) {
        be_refuse(ctx, BE_FULL);
        *pctx = ctx;
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    list_del(&e->link);
    rt->be_jobs--;
    res = e->job_func""")
    change(path, """    e->ctx = ctx;
    e->job_func = job_func;""", """    if (rt->be_refused != BE_OPEN) {
        rt->be_jobs--;
        js_free(ctx, e);
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    e->ctx = ctx;
    e->job_func = job_func;""")


def patch_engine():
    """Change only the C engine. The memory cases build this alone."""
    sys.path.insert(0, str(HERE))
    from fixes import install
    install_vm()
    install(change)


def patch():
    # A checkout always has .git and no marker. Only an archived private
    # copy may be patched, so neither guard can be met by accident.
    if Path(".git").exists() or not Path(".reserved-vm").is_file():
        raise SystemExit("use a recipe with its own private tree")
    dependencies()
    patch_engine()
    with Path("vendor/rquickjs-core/src/context/ctx.rs").open("a") as out:
        print((HERE / "context.rs").read_text(), file=out)


if __name__ == "__main__":
    patch()

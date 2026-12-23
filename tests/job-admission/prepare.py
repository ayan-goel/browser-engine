"""Prepare a private test build from two pinned archives, never the Cargo source tree."""
import os
from pathlib import Path
import sys
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "audit-scope"))
from sources import archive_files

PINS = {
    "rquickjs-sys": "cee271d0eeba64f0915b846cb7ae02e16faf3dfdffdca91731101d9d30fe3423",
    "rquickjs-core": "6657979a24d543e5fc66f32cef2f47ca82ce8eb55cec5f7d59a12b7b570bbf24",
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
        package = name + "-0.14.0"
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
        if entry.pop("checksum") != digest or entry["version"] != "0.14.0":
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
    /* JS_NewRuntime2 zeroes these fields before initializing job_list. */
    uint32_t be_jobs, be_timers;
    bool be_refused;""")
    start = "int JS_EnqueueJob(JSContext *ctx,"
    change(path, start, (HERE / "queue.c").read_text() + "\n" + start)
    change(path, """    e = js_malloc(ctx, sizeof(*e) + argc * sizeof(JSValue));
    if (!e)
        return -1;""", """    /* Reserve before allocation. A reentrant allocation must see
       the outstanding reservation. Never publish a failed entry. */
    if (rt->be_refused || rt->be_jobs >= BE_SLOTS - rt->be_timers) {
        rt->be_refused = true;
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    rt->be_jobs++;
    e = js_malloc(ctx, sizeof(*e) + argc * sizeof(JSValue));
    if (!e) {
        rt->be_jobs--;
        return -1;
    }""")
    change(path, """    list_del(&e->link);
    ctx = e->ctx;
    res = e->job_func""", """    ctx = e->ctx;
    /* Some internal callers do not propagate enqueue errors. A caught
       exception cannot authorize draining this terminal runtime. */
    if (rt->be_refused || rt->be_jobs == 0) {
        rt->be_refused = true;
        *pctx = ctx;
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    list_del(&e->link);
    rt->be_jobs--;
    res = e->job_func""")
    change(path, """    e->ctx = ctx;
    e->job_func = job_func;""", """    if (rt->be_refused) {
        rt->be_jobs--;
        js_free(ctx, e);
        JS_Throw(ctx, JS_NULL);
        return -1;
    }
    e->ctx = ctx;
    e->job_func = job_func;""")
    with Path("vendor/rquickjs-core/src/context/ctx.rs").open("a") as out:
        print((HERE / "context.rs").read_text(), file=out)


if __name__ == "__main__":
    if Path.cwd() == HERE.parents[1] or not Path(".queue-study").is_file():
        raise SystemExit("use run.sh with its private scratch tree")
    dependencies()
    install_vm()
    from worker import install
    install(change)

"""Connect only the disposable script worker to the test VM."""
from pathlib import Path


def install(change):
    src = Path("crates/script/src")
    tests = Path("crates/script/tests/supervisor")
    # Preserve the existing promise observer. The new counter is exact for
    # enqueues but cannot replace tracking of unsettled reactions.
    change(src / "admission.rs", "move |count: usize|", "move |ctx: Ctx<'_>, count: usize|")
    change(src / "admission.rs", "            state.timers.set(count);", """            if !ctx.be_resize_timers(count) {
                state.reject(Failure::Timers);
                return false;
            }
            state.timers.set(count);""")
    runtime = src / "runtime.rs"
    change(runtime, "pub mod measure;", "pub mod measure;\npub mod queue_study;")
    change(runtime, "        let result = self.context.with(|ctx| {", """        self.check()?;
        let result = self.context.with(|ctx| {""")
    change(runtime, "        self.admission.failure().map_or(Ok(()), Err)", """        self.admission.failure().map_or(Ok(()), Err)?;
        self.context
            .with(|ctx| match (ctx.be_refused(), ctx.be_heap_refused()) {
                (false, _) => Ok(()),
                (true, true) => Err(Failure::Heap),
                (true, false) => Err(Failure::Jobs),
            })""")
    (src / "runtime/queue_study.rs").write_bytes(Path(__file__).with_name("cases.rs").read_bytes())
    change(src / "main.rs", '        "task-time" =>', '''        "queue-study" => runtime::queue_study::run(),
        "task-time" =>''')
    change(tests / "mod.rs", '        ("task-time", Code(0)),',
           '        ("queue-study", Code(0)),\n        ("task-time", Code(0)),')
    # The ordinary observer counts by draining rejected jobs. In this
    # study the C runtime permanently refuses dispatch after overflow.
    measure = src / "runtime/measure.rs"
    text = measure.read_text()
    begin = text.index("    let mut count = 0;\n    while vm.runtime.is_job_pending()")
    end = text.index("\n}", begin)
    change(measure, text[begin:end], """    vm.context.with(|ctx| {
        assert_eq!(ctx.be_list_length(), ctx.be_job_count());
        Ok(u64::from(ctx.be_list_length()))
    })""")
    limits = tests / "limits.rs"
    text = limits.read_text()
    begin = text.index("    // Exposed registration")
    end = text.index('    for case in ["late-loop"', begin)
    change(limits, text[begin:end], """    // Every burst must fill exactly the shared ceiling and stop.
    assert_eq!(queued, [1000; 6]);

""")

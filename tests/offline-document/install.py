"""Extend only an archived, already patched VM reservation study."""
from pathlib import Path
import shutil
import sys

HERE = Path(__file__).resolve().parent
SRC = Path("crates/script/src")
sys.path.insert(0, str(HERE.parent / "job-admission"))
from prepare import change


def install():
    if (HERE.parents[1] != Path.cwd() or not Path(".queue-study").is_file()
            or Path(".git").exists() or not (SRC / "runtime/queue_study.rs").is_file()):
        raise SystemExit("expected the disposable reservation worker")
    shutil.copyfile(HERE / "reference.rs", SRC.parent / "examples/document-reference.rs")
    shutil.copyfile(HERE / "document.rs", SRC / "document.rs")
    (SRC / "document").mkdir()
    shutil.copyfile(HERE / "policy.rs", SRC / "document/policy.rs")
    change(SRC / "main.rs",
           "//! Development-only probes. No path accepts script source or document bytes.",
           "//! Disposable VM reservation and synthetic document studies.")
    change(SRC / "main.rs", "mod dom;", "mod document;\nmod dom;")
    change(SRC / "main.rs", '    if let [mode, name] = &args[..]', '''    if let [mode, ticket] = &args[..]
        && mode == "document"
    {
        return finish(document::run(ticket));
    }
    if let [mode, name] = &args[..]''')
    change(SRC / "page.rs", "pub fn open(source: &'static str) -> Result<Self, Failure> {",
           """pub fn open(source: &str) -> Result<Self, Failure> {
        Self::load(source, None)
    }

    pub fn load(source: &str, expected: Option<&[&str]>) -> Result<Self, Failure> {""")
    change(SRC / "page.rs", """        let vm = Vm::for_page()?;
        vm.task(|ctx| dom::install(ctx, dom.clone()))?;
        // Snapshot sources before running any handlers. This fixture path
        // has no script loader or script execution on later insertions.
        let scripts = dom.borrow().scripts();""",
           """        // INVARIANT: the actual parse must yield exactly the approved scripts
        // in order. Neither recovery nor a DOM edit may change this snapshot.
        let scripts = dom.borrow().scripts();
        if expected.is_some_and(|approved| scripts != approved) {
            return Err(Failure::Unknown);
        }
        let compiled = expected.is_none();
        let vm = Vm::for_page(compiled)?;
        vm.task(|ctx| dom::install(ctx, dom.clone(), compiled))?;""")

    # The general fixture bindings include a synthetic transport. Do not
    # install its Rust callbacks even for a page that never references them.
    change(SRC / "dom.rs", "shared: Shared) -> Result<()> {",
           "shared: Shared, compiled: bool) -> Result<()> {")
    change(SRC / "dom.rs", "    crate::offline::bind(&ctx, &api, shared.clone())?;",
           """    if compiled {
        crate::offline::bind(&ctx, &api, shared.clone())?;
    }""")
    change(SRC / "dom.js", "    globalThis.Event = Event;", """    if (!api.read) {
        delete globalThis.fetch;
        delete Element.prototype.requestSubmit;
    }
    globalThis.Event = Event;""")
    change(SRC / "admission.rs", "    fn reject(&self,", "    pub(crate) fn reject(&self,")
    change(SRC / "runtime.rs", """    pub fn for_page() -> Result<Self, Failure> {
        Self::build(true)
    }""", """    pub fn for_page(compiled: bool) -> Result<Self, Failure> {
        let vm = Self::build(true)?;
        if !compiled {
            // A thrown promise callback can otherwise look like a successful
            // job. Even a later handler cannot restore publication rights.
            let state = vm.admission.clone();
            vm.runtime.set_host_promise_rejection_tracker(Some(Box::new(
                move |_, _, _, handled| {
                    if !handled {
                        state.reject(Failure::Script);
                    }
                },
            )));
        }
        Ok(vm)
    }""")


if __name__ == "__main__":
    install()

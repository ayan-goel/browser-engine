"""Hostile scripts, hostile messages and attempts to reach the system."""
import os
from pathlib import Path
import signal
import struct
import sys
import time
import unittest

from cases import Case
from worker import CLICK, DEADLINE, OPEN, REQUEST, TURN, TYPE, VIEW

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "crates/script"
sys.path.insert(0, str(ROOT / "tests/script-memory"))
from memory_cases import CASES, IN_PAGE

DEADLINE_CODE, STACK, HEAP, JOBS, TIMERS, MEMORY, WALL, DOCUMENT = 10, 11, 12, 13, 14, 16, 17, 18


class Scripts(Case):
    def ends(self, script, *codes, before="<p id=out>x</p>"):
        with self.start() as worker:
            worker.ready()
            worker.raw(worker.packet(OPEN, f"{before}<script>{script}</script>".encode()))
            start = time.monotonic()
            self.assertIn(worker.status(), codes)
            self.assertLess(time.monotonic() - start, DEADLINE)

    def test_limits_end_the_run_without_a_frame(self):
        burst = "const p = Promise.resolve(); for (let i=0;i<1001;i++) p.then(() => {});"
        for script, code in (
            ("for (;;) {}", DEADLINE_CODE),
            ("Promise.resolve().then(() => { for (;;) {} })", DEADLINE_CODE),
            ("try { for (;;) {} } finally { for (;;) {} }", DEADLINE_CODE),
            ("const f = () => 1 + f(); f()", STACK),
            ("new ArrayBuffer(1 << 26)", HEAP),
            (burst, JOBS), (f"try {{ {burst} }} catch {{}} throw Error()", JOBS),
            ("const again = () => Promise.resolve().then(again); again()", JOBS),
            ("for (let i=0;i<1001;i++) setTimeout(() => {}, 1)", TIMERS),
        ):
            with self.subTest(script):
                self.ends(script, code)

    def test_known_counter_bypasses_hit_the_reserved_vm(self):
        # ADR 034 records both patterns passing the ordinary worker's guards.
        plain = """const plain = Promise.resolve(); plain.constructor =
            { [Symbol.species]: function(run) { run(() => {}, () => {}); } };"""
        self.ends(plain + """for (let i=0;i<600;i++) plain.then(() => {});
            async function step() { await 0; } for (let i=0;i<600;i++) step();
            for (let i=0;i<20000;i++);""", JOBS)
        # The second route forged refunds through a stack hook. Pages have no
        # such hook now. The queue study still proves the ceiling without it.
        reply = self.frame("<p id=out>x</p><script>" + plain + """
            Error.prepareStackTrace = (_, sites) => sites[1].getFunction();
            document.getElementById('out').textContent = typeof Error().stack;</script>""")
        self.same(reply, "<p>string</p>")

    def test_native_loop_ends_at_the_wall_clock(self):
        # No VM poll happens inside this search, so only the watchdog can act.
        self.ends("const a = 'a'.repeat(3e7); a.indexOf('a'.repeat(15e6) + 'b')", WALL)

    def test_document_work_stays_bounded(self):
        # Each case may meet the task, wall, memory or document limit first.
        some = (DEADLINE_CODE, HEAP, MEMORY, WALL, DOCUMENT)
        body = "document.querySelector('body')"
        self.ends(f"for (;;) {body}.appendChild(document.createElement('p'))", *some)
        # The depth limit throws an ordinary error before any edit, so the
        # page stays valid whether or not the script catches it.
        deep = self.frame("<p>x</p><script>let p = document.createElement('i'); for (;;) { const c "
                          "= document.createElement('i'); c.appendChild(p); p = c; }</script>")
        self.assertEqual(deep.errors, 1)
        self.same(deep, "<p>x</p>")
        page = f"""<p id=out>x</p><script>
            let top = document.getElementById('out');
            try {{ for (;;) {{ const c = document.createElement('i'); top.appendChild(c); top = c; }} }}
            catch {{}} </script>"""
        self.assertGreater(self.frame(page).length, 0)

    def test_hostile_events_and_timers(self):
        with self.start() as worker:
            worker.open("""<body style="margin:0"><input id=f><script>
                const f = document.getElementById('f');
                f.addEventListener('click', () => { for (;;) {} });</script>""")
            worker.raw(worker.packet(CLICK, x=10, y=10))
            self.assertEqual(worker.status(), DEADLINE_CODE)
        with self.start() as worker:
            worker.open("<script>setInterval(() => {}, 0)</script>")
            for _ in range(1000):
                worker.send(TURN)
            worker.raw(worker.packet(TURN))
            self.assertEqual(worker.status(), TIMERS)

    def test_stop_kills_a_busy_worker(self):
        with self.start() as worker:
            worker.ready()
            worker.raw(worker.packet(OPEN, b"<script>'a'.repeat(3e7).indexOf('a'.repeat(15e6)+'b')</script>"))
            time.sleep(0.1)
            worker.stop()
        with self.assertRaises(ChildProcessError):
            os.waitpid(-1, os.WNOHANG)
        self.assertGreater(self.frame("<p>next</p>").length, 0)


class Messages(Case):
    def refuse(self, change, opened=False):
        with self.start() as worker:
            if opened:
                worker.open("<p>x</p>")
                data = change(worker)
            else:
                worker.ready()
                data = change(worker)
            worker.raw(data)
            worker.child.stdin.close()
            self.assertEqual(worker.status(), 2)

    def test_malformed_open(self):
        def edit(at, value):
            def change(worker):
                data = bytearray(worker.packet(OPEN, b"<p>x</p>"))
                data[at:at + len(value)] = value
                return bytes(data)
            return change
        u32, u16 = struct.Struct("<I").pack, struct.Struct("<H").pack
        for at, value in (
            (0, b"BAD!"), (4, u32(8)), (4, u32(0)), (8, u32(0)), (8, u32(2)), (12, b"\0"),
            (12, b"\2"), (12, b"\7"), (13, b"\0"), (13, b"\4"), (14, b"\1"), (16, u32(0)),
            (16, u32(9)), (16, u32(0xFFFFFFFF)), (20, u16(0)), (20, u16(2049)), (22, u16(0)),
            (22, u16(2049)), (24, u32((1 << 20) + 1)), (28, u16(1)), (36, b"\1"), (40, b"\xff"),
        ):
            with self.subTest(at=at, value=value):
                self.refuse(edit(at, value))
        self.refuse(lambda w: w.packet(OPEN, b"<p>x</p>")[:REQUEST.size - 1])
        self.refuse(lambda w: w.packet(OPEN, b"<p>x</p>")[:-1])

    def test_malformed_sequence(self):
        def skip(worker):
            worker.operation += 1
            return worker.packet(VIEW)

        def repeat(worker):
            worker.operation -= 1
            return worker.packet(VIEW)
        for change in (
            skip, repeat, lambda w: w.packet(OPEN, b"<p>second</p>"),
            lambda w: w.packet(VIEW, b"x"), lambda w: w.packet(TYPE), lambda w: w.packet(TYPE, b"x" * 65),
            lambda w: w.packet(TYPE, b"\xc3"), lambda w: w.packet(VIEW, x=1),
        ):
            self.refuse(change, opened=True)

    def test_run_number(self):
        for ticket in ("0", "01", "+1", "-1", " 1", "4294967296", "one", ""):
            with self.subTest(ticket), self.start(ticket=ticket) as worker:
                self.assertEqual(worker.status(), 2)

    def test_stalled_message_ends(self):
        with self.start() as worker:
            worker.ready()
            worker.raw(b"B")
            self.assertEqual(worker.status(), WALL)

    def test_waiting_worker_stays_idle(self):
        # Neither a slow person nor a slow host may end an idle run.
        with self.start() as worker:
            worker.open("<p>x</p>")
            time.sleep(2.2)
            self.assertIsNone(worker.child.poll())
            self.assertEqual(worker.send(VIEW).length, 0)


class Engine(Case):
    """Memory cases from the engine advisory, through the whole page worker."""

    def test_memory_cases(self):
        for name, (script, _, expected) in CASES.items():
            expected = IN_PAGE.get(name, expected)
            script = script.replace("String(error)", "error.name")
            if name == "registry-unregister":
                script = "try { new FinalizationRegistry(() => {}); } catch (e) { result = e.name; }"
            if name == "stack-limit-leak":
                script = script.replace("200", "20000")
            # A garbage collection runs whenever the heap grows enough.
            script = script.replace("collect();", "{ const junk = []; for (let i = 0; i < 6000; i++) "
                                    "junk.push({ i }); }")
            page = f"""<p id=out>none</p><script>let result = null;\n{script}</script><script>
                const show = () => {{ document.getElementById('out').textContent = String(result); }};
                show(); setTimeout(show, 5);</script>"""
            with self.subTest(name), self.start() as worker:
                worker.open(page)
                self.same(worker.send(TURN, clock=9), f"<p>{expected}</p>")
                worker.child.stdin.close()
                self.assertEqual(worker.status(), 0)

    def test_page_surface_is_pinned(self):
        surface, names = ((SCRIPT / path).read_text() for path in ("src/runtime/surface.js", "fixtures/globals.txt"))
        # A picked file has no request binding at all.
        names = " ".join(name for name in names.split() if name != "fetch")
        page = f"""<p id=out>none</p><script>document.getElementById('out').textContent = {surface.strip()}</script>"""
        reply = self.frame(page, width=2048)
        self.assertEqual(reply.errors, 0)
        self.assertTrue(reply.pixels == self.frame(f"<p id=out>{names}</p>", width=2048).pixels)


class Authority(Case):
    def test_page_has_no_outside_objects(self):
        names = ("fetch XMLHttpRequest WebSocket EventSource Worker SharedWorker navigator location "
                 "localStorage sessionStorage indexedDB open require process std os Deno print load "
                 "readFile showOpenFilePicker FileReader File Blob alert importScripts window").split()
        page = f"""<p id=out>clean</p><script>
            const out = document.getElementById('out');
            for (const name of {names}) if (name in globalThis) out.textContent = name;
            for (const key of ['requestSubmit', 'click', 'showPicker', 'submit', 'innerHTML', 'src'])
                if (key in out) out.textContent = key;
            for (const file of ['./sibling.js', 'file:///etc/passwd', 'std', 'os'])
                import(file).then(() => {{ out.textContent = 'imported'; }}, () => {{}});
        </script>"""
        reply = self.frame(page)
        self.assertEqual(reply.errors, 0)
        self.same(reply, "<p>clean</p>")

    def test_references_and_pickers_do_nothing(self):
        # A click on each control yields a frame or silence, never a command.
        page = b"""<body style="margin:0"><input type=file id=f><a href="file:///etc/passwd">Go</a>
            <link rel=stylesheet href="sibling.css"><img src="file:///etc/passwd">
            <iframe src="sibling.html"></iframe><form action="/x"><button>Send</button></form>"""
        with self.start() as worker:
            worker.open(page)
            for x in range(4, 320, 40):
                for y in range(4, 100, 16):
                    reply = worker.send(CLICK, x=x, y=y)
                    self.assertLessEqual(reply.flags, 3)
                    self.assertEqual(reply.errors, 0)

    @unittest.skipUnless(os.path.isdir("/proc"), "Mac denial is checked in the signed app")
    def test_worker_cannot_open_anything(self):
        with self.start() as worker:
            worker.open("<p>x</p>")
            root = f"/proc/{worker.child.pid}"
            self.assertEqual(sorted(os.listdir(root + "/fd")), ["0", "1", "2"])
            with open(root + "/limits") as table:
                limits = {line[:25].strip(): line[25:].split()[:2]
                          for line in table.read().splitlines()[1:]}
            for name, value in (("Max file size", "0"), ("Max open files", "3"),
                                ("Max processes", "0"), ("Max core file size", "0"),
                                ("Max cpu time", "60")):
                self.assertEqual(limits[name], [value, value], name)


if __name__ == "__main__":
    unittest.main(verbosity=1)

"""Behavior of ordinary pages. Compare frames with a script-free page."""
import unittest

from cases import Case
from worker import CLICK, ERASE, NEVER, TURN, TYPE, VIEW


class Pages(Case):
    def test_scripts_run_in_order_and_match_a_static_page(self):
        source = """<p id=out>idle</p><script>
            const out = document.getElementById('out');
            out.textContent = 'A';
            Promise.resolve().then(() => out.textContent += 'B');
        </script><p>end</p><script type="text/javascript">
            out.textContent += 'C';
        </script><script type=module>out.textContent = 'module'</script>
        <script src="other.js"></script>"""
        reply = self.frame(source)
        self.assertEqual((reply.errors, reply.wait), (0, NEVER))
        self.same(reply, "<p>ABC</p><p>end</p>")

    def test_the_page_background_covers_the_window_below_a_short_page(self):
        for scale in (1, 2):
            reply = self.frame('<body style="background:#e8efe9"><p>Short', scale=scale)
            paper = bytes([0xe8, 0xef, 0xe9, 255])
            self.assertEqual((reply.pixels[:4], reply.pixels[-4:]), (paper, paper))
            self.assertEqual(self.frame("<p>Short", scale=scale).pixels[-4:], b"\xff" * 4)

    def test_click_reaches_the_element_under_the_pointer(self):
        source = """<body style="margin:0"><button id=a>One</button><div id=b
            style="height:40px">Two</div><p id=out>none</p><script>
            const out = document.getElementById('out');
            for (const id of ['a', 'b']) document.getElementById(id)
                .addEventListener('click', event => { out.textContent = event.target.getAttribute('id'); });
        </script>"""
        with self.start() as worker:
            worker.open(source)
            before = worker.send(VIEW)
            self.assertEqual(before.length, 0)
            # The far right of the block holds no text or painted color.
            blank = worker.send(CLICK, x=310, y=45)
            self.assertGreater(blank.length, 0)
            button = worker.send(CLICK, x=10, y=8)
            self.assertNotEqual(blank.pixels, button.pixels)
            self.assertEqual(worker.send(CLICK, x=310, y=99).length, 0)

    def test_click_follows_scroll_and_scale(self):
        source = """<style>#low { height:40px; background:red }
            #low.on { background:blue }</style><body style="margin:0"><div
            style="height:300px">Top</div><div id=low>Low</div><script>
            const low = document.getElementById('low');
            low.addEventListener('click', () => { low.className = 'on'; });
        </script>"""
        with self.start() as worker:
            first = worker.open(source, scale=2)
            self.assertGreaterEqual(first.content, 340)
            shown = worker.send(VIEW, scroll=295)
            self.assertIn(b"\xff\x00\x00\xff", shown.pixels)
            changed = worker.send(CLICK, x=150, y=20)
            self.assertIn(b"\x00\x00\xff\xff" * 50, changed.pixels)

    def test_typing_edits_only_the_focused_field(self):
        source = """<body style="margin:0"><input id=in><p id=out>empty</p><script>
            const field = document.getElementById('in');
            field.addEventListener('beforeinput', e => { if (e.data === 'x') e.preventDefault(); });
            field.addEventListener('input', () => {
                document.getElementById('out').textContent = field.value;
            });
        </script>"""
        with self.start() as worker:
            worker.open(source)
            self.assertEqual(worker.send(TYPE, b"lost").length, 0)
            self.assertTrue(worker.send(CLICK, x=20, y=10).editing)
            for text in ("Caf", "é", "x"):
                last = worker.send(TYPE, text.encode())
            self.assertEqual(last.length, 0)
            shorter = worker.send(ERASE)
            self.same(shorter, '<body style="margin:0"><input value="Caf"><p>Caf</p>')
            self.assertFalse(worker.send(CLICK, x=310, y=95).editing)

    def test_timers_follow_the_host_clock(self):
        source = """<p id=out>0</p><script>
            const out = document.getElementById('out');
            let n = 0;
            const id = setInterval(() => {
                out.textContent = ++n;
                if (n === 2) clearInterval(id);
            }, 100);
        </script>"""
        with self.start() as worker:
            self.assertEqual(worker.open(source).wait, 100)
            early = worker.send(TURN, clock=60)
            self.assertEqual((early.length, early.wait), (0, 40))
            first = worker.send(TURN, clock=100)
            self.assertEqual(first.wait, 100)
            self.same(first, "<p>1</p>")
            # A late turn fires once. It never replays the missed ones.
            late = worker.send(TURN, clock=900)
            self.assertEqual(late.wait, NEVER)
            self.same(late, "<p>2</p>")

    def test_ordinary_errors_are_counted_and_the_page_goes_on(self):
        source = """<p id=out>idle</p><script>throw Error('one')</script>
            <script>let = </script><script>Promise.reject(1)</script>
            <script>Promise.reject(1).catch(() => {}); throw null</script>
            <script>document.getElementById('out').textContent = 'on'</script>"""
        reply = self.frame(source)
        self.assertEqual(reply.errors, 4)
        self.same(reply, "<p>on</p>")

    def test_size_boundaries(self):
        limit = 256 * 1024
        for size in (limit - 1, limit):
            self.assertGreater(self.frame(b"<p>x</p>".ljust(size)).length, 0)
        with self.start() as worker:
            worker.ready()
            worker.raw(worker.packet(1, b"<p>x</p>".ljust(limit + 1)))
            self.assertEqual(worker.status(), 2)
        for axis in (1, 2048):
            self.assertEqual(len(self.frame("<p>x</p>", width=axis, height=axis).pixels),
                             axis * axis * 4)

    def test_close_between_operations_is_orderly(self):
        with self.start() as worker:
            worker.open("<p>x</p>")
            worker.child.stdin.close()
            self.assertEqual(worker.status(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=1)

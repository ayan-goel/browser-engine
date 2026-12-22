"""Run the C interfaces against disposable, offline Rust fixture processes."""
import ctypes as c
import os
from pathlib import Path
import subprocess
import sys

if not __debug__:
    raise SystemExit("The comparison requires enabled assertions")
work = Path(sys.argv[1])
release = Path("target/release").resolve()
service = c.CDLL(str(work / "service.so"))
client = c.CDLL(str(work / "page.so"))


class Receipt(c.Structure):
    _fields_ = [
        ("status", c.c_int32), ("url_size", c.c_size_t), ("body_size", c.c_size_t),
        ("url", c.c_uint8 * 64), ("body", c.c_uint8 * 2048),
    ]


class Display(c.Structure):
    _fields_ = [
        ("url", c.c_void_p), ("url_len", c.c_size_t), ("rgba", c.c_void_p),
        ("rgba_len", c.c_size_t), ("width", c.c_uint16), ("height", c.c_uint16),
        ("painted_bottom", c.c_uint16), ("link_top", c.c_uint16), ("link_bottom", c.c_uint16),
    ]


def bind(fn, result, *args):
    fn.restype = result
    fn.argtypes = args
    return fn


ptr, number, size = c.c_void_p, c.c_int32, c.c_size_t
open_tab = bind(service.study_open, ptr, c.c_char_p, c.c_uint64)
Poll = c.CFUNCTYPE(number, ptr, c.c_bool)
live = Poll(lambda context, partial: 0)
exchange = bind(service.study_exchange, Receipt, ptr, c.c_uint64, number, Poll, ptr)
close_tab = bind(service.study_close, c.c_bool, ptr)
new_page = bind(client.page_new, ptr)
step = bind(client.page_step, number, ptr, number, number, ptr, size, ptr, size)
packet = bind(client.page_packet, size, ptr, ptr, size)
free = bind(client.page_free, None, ptr)
display = bind(client.page_display, c.c_bool, ptr, c.POINTER(Display))


def render(page, sequence):
    # The native build supplies only comparison bytes. Send the assembled
    # request to a fresh guest and feed its own reply back to the owner.
    data = c.create_string_buffer(8192)
    count = packet(page, data, len(data))
    assert 0 < count <= len(data)
    request = data.raw[:count]
    assert request == (work / "inputs" / f"page-{sequence}.request").read_bytes()
    mode = {1: "--sheets", 2: "--images", 3: "--raster"}[sequence]
    worker = subprocess.run(
        [release / "isolated-renderer", "2", "1", str(sequence), mode],
        input=request, stdout=subprocess.PIPE, timeout=5, env={}, cwd="/", check=True,
    )
    assert worker.stdout == (work / "outputs" / f"page-{sequence}.reply").read_bytes()
    return step(page, -sequence, 0, None, 0, worker.stdout, len(worker.stdout))


binary = os.fsencode(release / "examples/controlled-broker")
assert not open_tab(binary, 7)
tab = open_tab(binary, 2)
page = new_page()
assert tab and page
try:
    action = 1
    for expected in [1, -1, 2, -2, 9, 10, 11, 3, -3]:
        assert action == expected
        assert not display(page, c.byref(Display()))
        if action < 0:
            action = render(page, -action)
            continue
        result = exchange(tab, 1, action, live, None)
        assert result.url_size <= len(result.url) and result.body_size <= len(result.body)
        action = step(page, action, result.status, result.url, result.url_size,
                      result.body, result.body_size)
    assert action == 0
    view = Display()
    assert display(page, c.byref(view))
    assert (view.width, view.height, view.rgba_len) == (1024, 1800, 7372800)
    assert view.link_top < view.link_bottom <= view.painted_bottom < view.height
    assert (view.link_top, view.link_bottom, view.painted_bottom) == (1080, 1106, 1194)
    address = b"https://fixture.test/color.html"
    assert view.url_len == len(address) and c.string_at(view.url, view.url_len) == address
    oracle = (work / "outputs/page-3.reply").read_bytes()
    assert c.string_at(view.rgba, view.rgba_len) == oracle[36:36 + view.rgba_len]
    assert step(page, 1, 0, None, 0, None, 0) == -(1 << 31)
    assert not display(page, c.byref(Display()))
finally:
    assert close_tab(tab)
    free(page)
print("Six broker receipts and three isolated replies matched through both C interfaces")

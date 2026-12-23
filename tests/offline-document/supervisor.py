"""A single owner for both pipes, the wall clock and terminal wait."""
import os
import selectors
import signal
import struct
import subprocess
import time

HEADER = struct.Struct("<4sIII")
FRAME = 320 * 100 * 4
MAX_REPLY = HEADER.size + FRAME


def accept(document, status, output):
    # No bytes are published until EOF, timely clean exit and an exact
    # match to the ticket still owned by this call.
    expected = HEADER.pack(b"PIX1", document, 1, FRAME)
    if (status or not document or len(output) != MAX_REPLY
            or output[:HEADER.size] != expected
            or output[HEADER.size + 3::4] != b"\xff" * (FRAME // 4)):
        raise ValueError("invalid frame")
    return output[HEADER.size:]


def transfer(child, data, deadline, hold_open, output):
    # A worker may stall in either direction. Refuse even one unexpected
    # byte without buffering a diagnostic or a second frame.
    with selectors.DefaultSelector() as events:
        for pipe in (child.stdin, child.stdout, child.stderr):
            os.set_blocking(pipe.fileno(), False)
            mode = selectors.EVENT_WRITE if pipe is child.stdin else selectors.EVENT_READ
            events.register(pipe, mode)
        while events.get_map():
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                if data:
                    raise RuntimeError("request write stalled")
                raise TimeoutError
            for key, _ in events.select(remaining):
                pipe = key.fileobj
                if pipe is child.stdin:
                    try:
                        data = data[os.write(key.fd, data):]
                    except BrokenPipeError:
                        # A malformed header may be refused before the body.
                        if hold_open:
                            raise
                        data = b""
                    if not data:
                        events.unregister(pipe)
                        if not hold_open:
                            pipe.close()
                else:
                    limit = 1 if pipe is child.stderr else MAX_REPLY + 1 - len(output)
                    chunk = os.read(key.fd, limit)
                    if not chunk:
                        events.unregister(pipe)
                    elif pipe is child.stderr or len(output) + len(chunk) > MAX_REPLY:
                        raise ValueError("unexpected worker output")
                    else:
                        output.extend(chunk)


def exchange(worker, document, data, *, hold_open=False):
    deadline = time.monotonic() + 2
    output = bytearray()
    with subprocess.Popen(
        [worker, "document", str(document)], cwd="/", env={}, close_fds=True,
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0,
    ) as child:
        try:
            try:
                transfer(child, data, deadline, hold_open, output)
                status = child.wait(timeout=max(0, deadline - time.monotonic()))
            except (TimeoutError, subprocess.TimeoutExpired):
                # Only the deliberate EOF stall may count as a passing kill.
                # A natural signal exit cannot satisfy this positive control.
                if not hold_open or output or child.poll() is not None:
                    raise TimeoutError("worker deadline") from None
                child.kill()
                if child.wait() != -signal.SIGKILL:
                    raise RuntimeError("unconfirmed kill")
                return child.returncode, b""
            if hold_open:
                raise RuntimeError("early execution")
            if not status:
                accept(document, status, output)
            elif output or status < 0:
                raise ValueError("failed worker returned bytes or crashed")
            if time.monotonic() >= deadline:
                raise TimeoutError("late exit")
            return status, output
        finally:
            # Never launch a replacement until the wait owner confirms exit,
            # including on timeout, a broken pipe or a failed assertion.
            if child.poll() is None:
                child.kill()
                child.wait()

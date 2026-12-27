# 290 · A destination for each inline frame

**Offline study · 2026-12-27 · M5 · J01–J03, S02–S03, V01–V04**

The [handoff](274-script-handoff.md) checked the document with the
broker and compared the entire wire header. Resizing a view can leave
the document current. Returning to the first size also makes the old
header match again. Comparing the number of pixels would even accept
a different aspect ratio.

## Host lifetime

Create a fresh destination with the trusted view at the start of each
operation. Keep the only lasting strong reference with the host. The
broker ticket, offer, reply reader and provisional frame carry a weak
reference. A completed ticket still leaves the scheduler if the host
has retired the destination. No offer then reaches the transfer.

The host drops its destination on resize, replacement or closure.
Check for its loss at each [write](288-inline-stop.md) and
[read](289-frame-stop.md) boundary. The I/O thread cannot preserve a
retired destination by waiting on a pipe. Checks cannot undo data
already delivered or interrupt a blocked call. The owner deadline
and forced stop remain necessary.

Require the original allocation at release, together with successful
exit and a current broker document. Consume both frame and destination
even on refusal. A weak reference keeps the allocation reserved until
the last check, so a later operation cannot reuse it. One allocation
per opening and reference counts at transfer boundaries avoid a
second wire counter or a global view table.

## Limits

The allocation is local to the test host. No pointer, new identifier
or authority crosses a pipe. The [signed study](277-inline-pipeline.md)
keeps the destination with its waiter. A future browser owner must
retire it on actual view changes and authenticate the launch route.
The application, first trial and public execution remain unchanged.

See [checks](../verification/script.md#inline-frame-destination) and
[results](../progress.md#inline-frame-destination).

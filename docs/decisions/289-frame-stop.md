# 289 · Stop during an inline reply

**Offline study · 2026-12-27 · M5 · J01–J03, S02–S03, V01–V04**

Extend the [opening stop](288-inline-stop.md) to the opposite direction.
Waiting for a complete surface before acting on cancellation can mean
reading another 16 MiB and waiting for EOF on a retired document.

## Receiver

Check the operation before reading any bytes, after a valid header
before allocating the surface, before each subsequent read and on both
sides of the EOF check. Return no pending frame if any check fails.
Read in slices of at most 64 KiB. A full-size surface takes at least
256 reads. Short reads add checks and stay within the same slice.
Fail on a read error, early EOF, impossible count or surplus byte.
The process owner still controls the wall deadline for a blocked read.

## Signed process

Request a synthetic 1,024 by 1,024 frame. After the complete header
and first 64 KiB of pixels, discard the partial surface and retire the
broker document. Transfer ownership of the open read end to the waiter
without reading more. Closing the pipe first could cause an ordinary
write failure and obscure whether Stop worked.

Require a [measured terminal wait](287-inline-usage.md) reporting
SIGKILL and silent diagnostics. The 4 MiB reply is intended to exceed
the study pipe's capacity. A worker that finishes early fails the
case. No sleep or timing estimate selects the stop point. Require a
fresh worker to return the correct complete frame afterward.

This is a driver test of a partially consumed reply. It does not measure
the exact number of bytes buffered by the kernel or demonstrate a
browser Stop action. Public pages, new permissions and the first
trial remain outside the study.

See [checks](../verification/script.md#stopping-an-inline-reply) and
[results](../progress.md#stopping-an-inline-reply).

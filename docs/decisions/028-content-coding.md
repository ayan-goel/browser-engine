# 028 · Controlled HTTP content coding

**Adopted for M4 component tests · 2026-12-21 · F01–F04, R07, S03**

## Boundary

This replaces the identity-only response restriction of
[ADR 016](016-resource-boundary.md). Keep GET serialization and the
[broker policy](022-offline-broker.md) unchanged. Supplying compressed
fixtures exercises a receiver independently of advertising support.
It gives the browser no authority to negotiate or request remote content.

Follow [RFC 9110 §8.4](https://www.rfc-editor.org/rfc/rfc9110#section-8.4).
For deflate require [zlib](https://www.rfc-editor.org/rfc/rfc1950) around
[DEFLATE](https://www.rfc-editor.org/rfc/rfc1951). For
[gzip](https://www.rfc-editor.org/rfc/rfc1952) accept one member. Require
all checksums and lengths. A single stream gives an unambiguous endpoint
and excludes legal concatenated gzip files. Never retry as raw DEFLATE,
stack codings or ignore trailing input. Limit optional fields by the
existing encoded allowance. Skip extra bytes, names and comments without
interpreting or retaining them. Check the optional header CRC when present.

Allow only a single coding token, case-insensitively. Repeated identity
fields retain their previous framing behavior and still fail static policy.
204, 205 and 304 retain their bodyless framing rules. For other statuses
an empty coded representation needs a complete stream encoding zero bytes.
A zero-length gzip payload is invalid.

## Ownership and failure

Reuse the [PNG decoder's](010-image-decoding.md) bounded history and
Huffman validation through one local crate. This preserves separate HTTP
and image budgets without introducing external code or a dependency
between engine and broker. Parsing a complete body afterwards would be
simpler but retain another full buffer and delay partial accounting until
the last read. Instead keep a bit cursor, dynamic table state and the
advertised history window, at most 32 KiB. Accept only complete tokens
before advancing state. Each output byte passes through a fallible sink,
including bytes copied from overlapping matches.

HTTP limits encoded bytes across all chunks. The document owns the
cumulative decoded balance across hops and concurrent responses. The
response owns private output until both framing and checksums succeed.
A coding, budget or framing failure retires the decoder. Cancellation
between reads drops the state and preserves charges. The trusted driver
still controls read sizes and deadline checks. A single synchronous push
cannot be preempted. Measure worst-case time and aggregate memory before
public use.

Original headers describe the wire representation. The framing API returns
decoded bytes and preserves these headers for policy checks. A consumer
must never decode that body again. The broker releases no headers and
still requires complete static policy checks, including for redirects.
Checksums detect corruption and confer no transport trust.

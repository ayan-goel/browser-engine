# 024 · Keep normal fixture records separate from reader state

**Adopted 2026-12-21 · M2 · B10, P01–P04 · Extends [013](013-one-engine.md)**

## Authority and intent

The trusted shell identifies the window mode. Only normal windows may
read or edit records. Never derive mode from page input. Supply only
successful committed fixture addresses for visits, never drafts or
provisional state. Require user confirmation of the exact displayed key
before bookmarking. Only explicit rename can attach a short name. No
title, automatic label, timestamp, page text or arbitrary address enters
a record. A label is plain user input, unsuitable for storing secrets.

Recording and restoration are independently opt-in. The three approved
documents bound the recent list and bookmarks. Full tab replacement preserves
order and duplicates for one ordinary window, up to 16 entries. Reject the
entire replacement if any address needs redaction. A candidate is just a
key for subsequent deliberate selection. It grants no navigation authority.
Leave native window restoration disabled.

## Alternatives and costs

A generic URL database would keep more browsing context but require
redaction and migration before use. The small fixture allowlist makes
exact matching possible. A new route must be separately approved here.
The history list loses repeat counts and the tab list omits geometry,
selection and per-tab history. Case-insensitive search uses Unicode lowercase
without normalization. Names omit much punctuation to keep controls and
URL syntax out of records.

Pass the revision observed when an edit was requested. Advance it even on
empty clears. Compared with a queue of snapshots, this requires the caller
to refresh after a competing edit but prevents a delayed save from restoring
cleared records. Never retry stale edits automatically.

## Atomic local storage

Use only a shell-supplied, existing, private app directory under trusted
ancestors. The shell owns that directory exclusively. Under it create
`OfflineReader` with mode 0700, take a nonblocking exclusive advisory lock
on the directory, and require regular, owner-only, single-link files.
Rust 1.88 lacks stable file locking, so isolate Unix `flock` and `geteuid`
in the storage module. A lock on the snapshot would follow the old inode
after replacement. This protocol assumes a local volume, cooperating writers,
no permissive ACLs and no hostile same-user process swapping paths.

The v1 format begins with `BEPR`, a version byte, a little-endian u64
revision and two flag bytes. Each list has a byte count. Key bytes 1–3 are
index, guide and color. Bookmarks add a byte length and UTF-8 name. The final
little-endian FNV-1a 64 checksum detects accidental damage. Still validate
every field and reject trailing bytes. No unsupported version, including any
retired host data, has a migration path. Use a new folder instead.

Create `pending` exclusively with mode 0600. Sync its contents, rename to
`records` and sync the directory. Abandon a pending file on restart after
validating the committed state. No backup may repopulate cleared records.
A failed final sync leaves an uncertain durable result. Reload before any
new action. File deletion does not imply secure erasure or removal of OS
backups. Replacing up to 243 bytes per edit trades extra syncs for a simple
commit point without a database dependency. This design is fixture-only.

## Native calls

Version the fixture-only C request and reply independently of the disk file.
Open and close the store per request on a background worker. This incurs
another lock and read but avoids a shared mutable handle and stale cache.
Reject private calls before reading fields or touching disk. Request bytes
live only during dispatch. Reply rows reference Rust-owned buffers until
explicit release, including on failure. Copy before returning to Swift.
A search omits tab candidates. An empty result never signals successful
mutation by itself. Check status and revision. No reader has this interface.

## Lock release

Revision 0.44 releases the directory lock explicitly on normal Store
teardown. On Unix, duplicate descriptors share an open file description.
A concurrent launch may hold one until close-on-exec. Relying only on the
last close can reject the next legitimate edit. Keep the nonblocking
exclusive acquisition and stale revision checks. A second owner still
gets Busy during an active transaction. This costs one unlock syscall and
does not turn an uncertain commit into an automatic retry. The last close
remains a fallback on abnormal exit.

# 328 · Page scripts run once, in a worker of their own

**Accepted · 2026-12-31 · M4, M5, F01–F04, J01–J03, S01–S04, V01–V04 · Revision 1.91**

DuckDuckGo's home page was blank and many sites lacked their menus. Ayan
approved scripts on public sites in [ADR 272](272-inline-script-policy.md),
then same-site data and longer tasks on 2026-12-31.

## Design

Between the document and its first scan, the session sends the page to a
third kind of child, `Script`. It answers with a list of files that it needs
or with a finished document. Each run starts over with more files, with the
same clock and the same random numbers, so a run asks for what the last one
asked. The sealed renderer draws the result like any other page.

- **No new authority.** The launcher starts `Script` as it starts `Raster`:
  paused, checked by name and hash, with two pipes, and gone before the next
  call. Before it reads a byte it proves that files and sockets are denied.
  Only it links a script engine, and only the broker has the network.
- **No pixels beside the network.** All runs end before the broker's child
  does, which ends before the first frame, as before.
- **Files.** A page's own script files may come from any host it names, like
  its sheets. What a running script asks for must be on the same site: the
  same host, with or without `www`, or a subdomain, over HTTPS at every
  redirect. GET only, no cookies, no credentials. POST fails in the page.
- **Policy.** The broker applies `script-src`, `connect-src` and `sandbox`.
  Nonces and hashes are not checked, so those inline scripts stay off.
  Code from strings stays off everywhere.
- **Limits.** The heap, stack and job limits of S03 hold. One task may use the
  whole 1.5 s of a run, because most pages begin with one long task: with
  100 ms, 11 of 28 sites finished, without it 23. The watchdog still ends
  the process two seconds after its start.
- **Failure.** A stopped run, a lost worker or a result with much less text
  leaves the server's document.

## What scripts see

The model covers the common DOM, events, timers, `fetch`, modules and custom
elements. There is no layout. Elements that show count as wide as the window
and in view. Sheets decide which ones show, since many libraries ask first.
They are fetched once and then handed to the renderer.

A page with 1,000 letters of text waits for 16 script files at most. With
more, its scripts cost seconds and changed little in 24 measured front pages.
Hosts that only count visits or sell ads are left out. The worker never runs
a robot check.

## Costs and gaps

[Presses](330-presses.md) came a day later. Canvas drawing, workers, storage that lasts and
sockets are missing. Sites that need a login, a POST or another site's data
stay incomplete, YouTube among them. `relative-path` enters the build as a
part of the module loader in `rquickjs`.

Running scripts beside a visible page was rejected, since the network child
would have to live next to its pixels. So was scripting inside the renderer,
which would put an engine for hostile code next to the drawing code.

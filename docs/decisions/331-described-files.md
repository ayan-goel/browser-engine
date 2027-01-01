# 331 · Files that a page describes by digest

**2027-01-01 · M4, R02, R05, F03, J01, S01–S02 · Revision 1.94**

A page can say which file it means with `integrity`. Nothing here could check
that, so a sheet with the attribute was left out and its page had no style.
Kubernetes, NumPy, cdnjs and the Bootstrap documentation were among them.

Sheets and scripts are now compared with the strongest digest that the
attribute names, as [the standard](https://www.w3.org/TR/SRI/) asks. A file
that differs styles nothing and never runs. An attribute without a known kind
of digest asks for nothing and has no effect.

- The sealed renderer judges each sheet as it came, before it moves the
  addresses in it. The script worker judges each script before its first run.
- A digest of the wrong length can match no file, so nobody asks for one.
- The `Integrity-Policy` header still blocks what it names.

SHA-256, SHA-384 and SHA-512 are written out in the engine. The library that
checks certificates is not available to the renderer, and this keeps it out.
Digests of 300 lengths agree with an independent implementation.

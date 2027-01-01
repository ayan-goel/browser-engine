# 326 · Read the sheets that sheets import

**2026-12-31 · M4, R02, R05, B06, S03 · Revision 1.89**

The Python documentation and many older sites keep most rules in a sheet that
another one names with `@import`. Those pages showed as bare lists.

- **Rounds.** The first scan for sheets may run up to three times. It gets the
  sheets fetched so far and names only new ones. The session repeats it when a
  sheet of the last round mentions an import, so other pages pay nothing.
- **Authority.** The manifest drops a name that it has already seen and checks
  each new one like a linked sheet. The broker sees ordinary fetches. Content
  policy, the limits of 128 names and 12 MiB, and the sequence stay the same.
- **Cascade.** An imported sheet applies in the place of its statement, with
  its media query and layer. `supports()` conditions are not judged, and such a
  sheet stays out. The depth and the charge for repeated uses end cycles.

Four smaller changes belong to the same comparison of sites.

- A media query may bound a width by a sum such as `calc(1120px - 1px)`.
  Wikipedia writes its narrow layouts so, and articles start on the first
  screen now.
- A page that runs out of fuel first loses its pictures over 64 KiB. Logos
  survive that, and only then do all pictures go
  ([ADR 324](324-renderer-cost.md)).
- Icon fonts that draw words, such as Material Icons, take no room. A missing
  arrow is better than `arrow_drop_down` in a menu.
- The new inflate loop could stop with output still due when the last input
  bits stood for more than one window. The release suite found it before it
  was merged. A test covers every fill level now.

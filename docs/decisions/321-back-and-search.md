# 321 · Return to pages with a query and search from the address

**2026-12-31 · M4, D01, B06–B09, F01–F02, P01 · Revision 1.78**

History left out every page whose address had a query. Discussion pages and
search results use one, so Back jumped past what a person had just read. Site
search also refused most real forms, which carry hidden values, and words in
the address field were an error.

- **History.** Keep an ordinary page with a query like any other. Return to it
  from memory, or ask again with the same GET. A page that came from submitted
  words returns from memory only. It leaves history with its copy, so moving
  back never submits words again. Reload of such a page stays unavailable.
- **Forms.** Offer the one text or search field of a GET form beside hidden
  values, boxes, menus and named buttons. Send only the field that the person
  filled. A password, address, file or second text field still withdraws the
  offer, as does a button that names another destination.
- **Address.** Send words to DuckDuckGo's page without scripts. Treat text as
  words only if no spelling of it could name a host or a file, so a mistyped
  or refused address is never disclosed. The result page names its recipient.
  A typed `http` address is tried over HTTPS.

This replaces the exclusions in [ADR 317](317-site-search.md) for hidden
values, named buttons and an address provider. Its recipient check, sheet,
length limit and field names stay. The cost is that results depend on one
provider, and that a site which needs its hidden values can answer differently.

## Result links

**2026-12-31 · Revision 1.81.** Each result leads through a wrapper page that
moves on by script or a refresh. Neither runs here, so a pressed result showed
an empty page. When a person presses such a link, open the destination it
names instead. Only that provider's exact wrapper address is read, strictly
decoded and unwrapped once. The destination then meets every rule of an
ordinary link. One that this browser refuses leaves the wrapper as it was.

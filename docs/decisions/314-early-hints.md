# 314 · Ignore public preload hints

**2026-12-28 · M4 · F02–F04**

A server can send [103 Early Hints](https://www.rfc-editor.org/rfc/rfc8297#section-2)
before its final response. Rejecting every 103 loses the page. Acting on
a hint would start work before the document’s policy is known.

On public page requests only, accept up to four bodyless 103 blocks with
zero or more syntactically valid Link fields. Drop each field immediately.
Keep the same pin, request, deadline, 100-field limit and 64 KiB metadata
budget. Bound empty blocks separately. A hint cannot complete a load, set
policy or reserve a fetch. Keep the [original refusal](070-static-response-review.md)
for other informational statuses, protocol switches, controlled fixtures
and security updates. Other hint fields remain outside this subset.

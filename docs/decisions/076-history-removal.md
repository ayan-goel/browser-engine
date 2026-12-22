# 076 · Remove one ordinary visit

**M2 fixtures · B03, B10, D01, P04 · Extends [024](024-offline-profile.md) and [044](044-native-library.md)**

## Confirmed identity

The ordinary Library reviews one complete, undecorated fixture key.
Accept search results only at the displayed revision. Keep the key
and revision together through confirmation. Bind each button to the
review that created it. Ignore actions after cancellation or dismissal.
Row numbers can change after filtering or a competing commit. Require
an idle store and the same revision at dispatch. A one-row edit cannot
follow a pending save with an updated ticket. Require another review
after a conflict.

Action 13 carries one exact key. A missing visit leaves the profile
unchanged, even when Saved Tabs contains the key. Remove every matching
tab in the same v1 replacement as the visit. Disabling recording does
not prevent removal. Preserve order, duplicates of other keys, bookmarks,
preferences and open readers. No additional record or capture source.

## Reopen during replacement

The [reader](046-reader-navigation.md) owns the authoritative navigation
stacks. Looking only at its current address misses Back and Forward.
An extra list of every page visited would retain discarded branches.
Instead, a synchronous query checks the retained reader on its owner
thread, once per check while removal is pending. This costs a linear
scan of that tab's history. It exports no addresses. A stale frame or
invalid key cannot authorize retention.

Until completion, ignore matching visits and prevent matching readers
from entering or leaving the closed tab slot through user actions. Continue
to accept unrelated activity under the existing queue bounds. On
success or a failed final directory sync, revoke matching closed readers
in all windows of the same Library before lifting the block. A stale
disk revision leaves prior closed readers available. Immediate irreversible
revocation would lose them on that refusal. An uncertain write still
requires explicit reload. Never replay the edit. A later deliberate visit,
close or window save can record that page again.

# 134 · Terminal usage for one Rust broker child

**Offline · 2026-12-22 · M4 · A03, N01–N02, S02–S03**

Extend [ADR 087](087-broker-stop.md#wait-ownership) for the ordinary
Rust owner on Linux and macOS. Replace its status-only wait with
[wait4](../../crates/broker/src/ipc/launch/process/wait.rs) on the same
positive PID with WNOHANG. Concurrent tabs rule out using differences
between cumulative child CPU counters. A cumulative peak can also
belong to an earlier child. Neither identifies this wait.

## Disposition

Retain [exclusive wait rights](082-broker-stdio.md), normal SIGCHLD
handling, no automatic or independent reaping and no descendants. Only
a zero wait result permits immediate SIGKILL. Under these assumptions
even an intervening exit leaves the child waitable and prevents PID
reuse. A successful signal still needs a matching terminal status.
A lost wait right or a foreign result permanently disarms the owner
and retains its slot. An interrupted wait shares the original cleanup
deadline. A nonterminal notification leaves the child owned.

[ADR 236](236-worker-contract.md#as-built) replaces the release on unusable
measurements. That slot now stays charged.

Only a matching exit or signal consumes the wait. Release that reservation
even on abnormal exit or unusable measurements. Return a cleanup error
in either case, preserving any triggering operation. Do not retry the
signal or the wait on a consumed identity. The existing 250 ms polling
allowance covers each cleanup attempt and makes no scheduling guarantee.

## Evidence

Read [user and system time](https://man7.org/linux/man-pages/man2/getrusage.2.html)
in microseconds and add with checked arithmetic. Reject negative fields,
fractions above 999,999, overflow, zero total CPU or a nonpositive peak.
Scale Linux KiB by 1,024 with an overflow check. Keep Darwin bytes as
returned, as in the [signed study](069-page-resources.md#ownership-and-readings).
A very short run below clock resolution can therefore fail closed.

Keep one status and measurement pair per tab until its next successful
spawn. Use the retiring worker's document number because replacement
spends the new number before retiring the old child. The caller can read
a matching abnormal exit too. The lookup confers no authority and cannot
replace checking the operation and close results. No PID, counters or
new fields cross a pipe. The signed study's aggregate report is unchanged.

The [resistant child](../verification/network.md#broker-terminal-usage)
uses the normal Rust launch path with synthetic inputs. This does not
combine [Foundation launch binding](131-bound-broker.md) with forced
termination. The ordinary service still assumes a trusted unchanged
bundle. Keep live enforcement, descendant isolation, signed integration
and [public access](../gates.md#m4--static-browsing) open.

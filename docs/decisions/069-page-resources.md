# 069 · Resource accounting for one signed page

**Test only · 2026-12-22 · M4 · A03, S03, V03**

Measure the [combined client](063-controlled-page.md) on its existing tab 2
through both services and the offscreen presentation. Preserve the controls
and the [worker budgets](035-worker-limits.md). A second timing driver
would omit copies and risk measuring a different workload.

## Ownership and readings

macOS launches the services outside the client's wait tree. Only in
`PAGE_STUDY`, allow one scalar report per existing signed connection.
Return parent CPU, peak RSS, sampled heap, child CPU and child peak RSS.
An early or repeated request returns five zeros. Require the same service
PIDs and positive readings. No new paths, handles, permissions or payload
fields. A compromised service could misreport. Trust the local builds only.

- Add user and system microseconds from public Darwin `getrusage`. The
  host starts at driver construction on row 28 and ends after presentation
  checks including both captures. The launcher starts just before sending
  row 27's reply, so its delta includes that send and later refusal checks.
  The broker includes cold startup. Both services finish at their report
  in row 30. This includes diagnostic overhead and excludes later teardown.
- Reuse [wait4](049-launch-study.md) on each renderer reap. Sum CPU
  and take the largest of the three RSS peaks because no two overlap.
  The broker retires its sole tab under the existing lock after six
  exchanges. Read `RUSAGE_CHILDREN` only then. The original close path
  kills a still-running child and waits. This measures its usage without
  claiming a clean broker exit.
- Add those two child RSS figures to three lifetime `ru_maxrss` readings
  in bytes. Peaks may include earlier rows, shared pages and different
  instants. The sum is conservative for the observed processes through
  their readings. It cannot establish simultaneous footprint.
- Sample all malloc zones with `malloc_zone_statistics(nil, …)`. Add the
  largest `size_in_use` for each parent. Sample at service work and host
  receipt boundaries, after the host pixel copy and at each report. The
  Mac returned zero for `max_size_in_use`. Live samples miss transients,
  child heaps and memory outside malloc.

The [study ceilings](../../SPEC.md#security) allow one worker CPU budget
for this small page, two worker RSS budgets for the combined native and
interpreted paths and one for the three sampled heaps. These are coarse
fixture failure thresholds with room for OS variation. Apply them to
every run. Do not smooth excesses, compare speeds or infer a live limit.

## Deterministic byte counts

The [counters](../../tests/page-study/PageBudget.swift) charge accepted
bulk bytes twice, once on each pipe hop. Five URLs total 157 bytes and
bodies total 4,027. The local 404 has no bulk bytes. Request lengths
are 1,772, 2,535 and 4,137. Replies are 45, 83 and 7,373,277. This gives
14,772,066 bytes. Exclude broker private request names and framing, XPC
control archives, probes, refused packets and test capture output.

Count selected host buffer lengths cumulatively. Charge URL and body
receipt, two more body copies, three 8,192-byte staging buffers, signed
request references, received and reference replies, and two 7,372,800-byte
RGBA buffers for Rust and Swift. This gives 29,537,668 bytes. Logical
copies can share storage. Spare capacity, parser scratch, graphics surfaces
and framework copies are outside this count. Two frame traversals fit
16 MiB and four host frame buffers fit 32 MiB with room for metadata.
Pin both totals to catch missing charges even below those ceilings.

These are test verdicts after bounded transfers. Keep per-message checks
before allocation and existing deadlines. See [verification](../verification/network.md#signed-page-resources)
for boundaries and open production work.

[ADR 090](090-broker-lease.md) requires a checked Rust close before
reporting broker child usage. The same five thresholds still apply.

[ADR 077](077-page-pressure.md) adds a separate pair of clients with a
barrier before the last exchange. Keep this serial baseline independent.

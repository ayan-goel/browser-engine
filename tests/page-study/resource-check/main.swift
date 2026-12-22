import Foundation

func check(_ ok: Bool, line: Int = #line) {
    guard ok else {
        fputs("Page resource check failed at \(line)\n", stderr)
        exit(1)
    }
}

// Split each charge so an individually valid final reading can still
// exceed the page ceiling. A refusal cannot wrap or change the total.
for limit in [3_000_000, 512 << 20, 256 << 20, 16 << 20, 32 << 20] {
    var counter = PageCounter(limit)
    check(counter.add(limit - 1))
    check(counter.add(1))
    check(!counter.add(1))
    check(!counter.add(Int.max))
    check(!counter.add(-1))
    check(!counter.add(0, copies: 0))
    check(counter.total == limit)
}

func readings(cpu: Int = 1, rss: Int = 1, heap: Int = 1) -> Bool {
    var totals = PageTotals()
    return totals.record(cpu: 1, rss: 1, heap: 1) &&
        totals.record(cpu: cpu, rss: rss, heap: heap)
}

for delta in [-1, 0, 1] {
    check(readings(cpu: 3_000_000 - 1 + delta) == (delta <= 0))
    check(readings(rss: (512 << 20) - 1 + delta) == (delta <= 0))
    check(readings(heap: (256 << 20) - 1 + delta) == (delta <= 0))
}
for invalid in [0, -1, Int.max] {
    check(!readings(cpu: invalid))
    check(!readings(rss: invalid))
    check(!readings(heap: invalid))
    var child = PageTotals()
    check(!child.child(cpu: invalid, rss: 1))
    check(!child.child(cpu: 1, rss: invalid))
}

var traffic = PageTraffic()
check(traffic.delivery(url: 17, body: 111))
check(traffic.delivery(url: 0, body: 0))
check(traffic.request(100))
check(traffic.reply(200))
check(traffic.pixels(300))
check(traffic.bulk.total == 2 * (128 + 100 + 200))
let deliveryCopies = 128 + 222
let rendererCopies = 8192 + 100 + 400 + 600
check(traffic.buffers.total == deliveryCopies + rendererCopies)
check(!traffic.matchesFixture)
check(!traffic.reply(Int.max))
check(!traffic.pixels(Int.max))

for delta in [-1, 0, 1] {
    var wire = PageTraffic()
    check(wire.reply((8 << 20) + delta) == (delta <= 0))
    var copies = PageTraffic()
    check(copies.pixels((16 << 20) + delta) == (delta <= 0))
}

// The independent signed reference pins the byte lengths for both scans
// and the complete raster. Omission and double accounting must both fail.
var fixture = PageTraffic()
check(fixture.delivery(url: 157, body: 4027))
for (request, reply) in [(1772, 45), (2535, 83), (4137, 7_373_277)] {
    check(fixture.request(request))
    check(fixture.reply(reply))
}
check(!fixture.matchesFixture)
check(fixture.pixels(7_372_800))
check(fixture.matchesFixture)
check(fixture.reply(1))
check(!fixture.matchesFixture)

print("Page resource boundary checks passed")

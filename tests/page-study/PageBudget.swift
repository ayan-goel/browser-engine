struct PageCounter {
    private let limit: Int
    private(set) var total = 0

    init(_ limit: Int) { self.limit = limit }

    mutating func add(_ amount: Int, copies: Int = 1) -> Bool {
        // INVARIANT: Reject before multiplying or adding peer counts.
        guard amount >= 0, copies > 0, amount <= (limit - total) / copies else { return false }
        total += amount * copies
        return true
    }
}

// The fixed page must fit a single worker's CPU allowance, two resident
// allowances across the process tree and one for sampled parent heaps.
// Any missing measurement or failed charge invalidates the entire run.
struct PageTotals {
    private(set) var cpu = PageCounter(3_000_000)
    private(set) var rss = PageCounter(512 << 20)
    private(set) var heap = PageCounter(256 << 20)

    mutating func record(cpu: Int, rss: Int, heap: Int) -> Bool {
        cpu > 0 && rss > 0 && heap > 0 &&
            self.cpu.add(cpu) && self.rss.add(rss) && self.heap.add(heap)
    }

    mutating func child(cpu: Int, rss: Int) -> Bool {
        cpu > 0 && rss > 0 && self.cpu.add(cpu) && self.rss.add(rss)
    }
}

struct PageTraffic {
    // Charge each accepted payload on both pipe hops. The 1024 × 1800
    // fixture fits two traversals and four host frame buffers respectively.
    private(set) var bulk = PageCounter(16 << 20)
    private(set) var buffers = PageCounter(32 << 20)
    static let staging = 8192

    // These two totals are independently reproducible from the fixed
    // fixture lengths in ADR 069. A missing hook must fail below the cap.
    var matchesFixture: Bool {
        bulk.total == 14_772_066 && buffers.total == 29_537_668
    }

    mutating func delivery(url: Int, body: Int) -> Bool {
        // The host splits out the body and Rust owns another copy.
        bulk.add(url, copies: 2) && bulk.add(body, copies: 2) &&
            buffers.add(url) && buffers.add(body, copies: 3)
    }

    mutating func request(_ count: Int) -> Bool {
        bulk.add(count, copies: 2) && buffers.add(Self.staging) && buffers.add(count)
    }

    mutating func reply(_ count: Int) -> Bool {
        // The client compares the pipe buffer against a separate signed oracle.
        bulk.add(count, copies: 2) && buffers.add(count, copies: 2)
    }

    mutating func pixels(_ count: Int) -> Bool {
        // The checked Rust raster stays live through the Swift handoff.
        buffers.add(count, copies: 2)
    }
}

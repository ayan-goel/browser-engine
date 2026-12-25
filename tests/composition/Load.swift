#if !COMPOSITION_ACCESS
import Foundation

// Eight tabs share the two ordinary signed services. One load stops in the
// middle, a ninth waits for its slot and refused messages arrive between
// valid pages. Nothing here can reach a service except through its client.
private final class Answers: @unchecked Sendable {
    private let lock = NSLock()
    private let ready = DispatchSemaphore(value: 0)
    private var items = [UInt64: BrokerReceipt]()

    func put(_ receipt: BrokerReceipt) {
        lock.withLock { items[receipt.document] = receipt }
        ready.signal()
    }

    func wait(_ count: Int) throws -> [UInt64: BrokerReceipt] {
        for _ in 0..<count { try expect(ready.wait(timeout: .now() + 20) == .success) }
        return lock.withLock { defer { items.removeAll() }; return items }
    }

    var isEmpty: Bool { lock.withLock { items.isEmpty } }
}

private let page = Data("https://fixture.test/color.html".utf8)
private let tabs: ClosedRange<UInt64> = 1...8
// Enough pages to keep one renderer worker busy beside the held documents.
private let rounds = 12

private func submit(_ broker: BrokerClient, _ answers: Answers, _ document: UInt64, _ operation: UInt64,
                    _ role: UInt8, _ text: Data) {
    // Tab and document numbers match, so a crossed reply is visible.
    broker.submit(tab: document, document: document, operation: operation, role: role, text: text,
                  until: BrokerPipe.now + BrokerLimits.exchange) { answers.put($0) }
}

private func release(_ broker: BrokerClient, _ document: UInt64) throws {
    let done = DispatchSemaphore(value: 0)
    var clean = false
    broker.cancel(tab: document, document: document) { clean = $0; done.signal() }
    try expect(done.wait(timeout: .now() + 6) == .success && clean)
}

private func documents(_ broker: BrokerClient) throws {
    let answers = Answers()
    for tab in tabs { submit(broker, answers, tab, 1, 0, page) }
    for (tab, receipt) in try answers.wait(tabs.count) {
        try expect(tabs.contains(tab) && receipt.status == BrokerLoaded && receipt.url == page)
    }
    // One origin holds eight documents. The next must wait, not fail.
    let late = Answers()
    submit(broker, late, 9, 1, 0, page)
    for tab in tabs {
        let part = tab == 3 ? "held.png" : tab % 2 == 0 ? "color.css" : "pattern.png"
        submit(broker, answers, tab, 2, tab % 2 == 0 ? 1 : 2, Data(part.utf8))
    }
    for (tab, receipt) in try answers.wait(tabs.count - 1) {
        try expect(tab != 3 && receipt.operation == 2 && receipt.status == BrokerLoaded && !receipt.body.isEmpty)
    }
    // Hold the full state for a second. The ninth must still be waiting, and
    // the sampler outside can then see every worker at once.
    Thread.sleep(forTimeInterval: 1)
    try expect(late.isEmpty)
    // Stop the stuck load. Its slot returns only with a confirmed end.
    try release(broker, 3)
    let stopped = try answers.wait(1)
    try expect(stopped.keys.elementsEqual([3]) && stopped[3]!.status == BrokerLost && stopped[3]!.body.isEmpty)
    let next = try late.wait(1)
    try expect(next.keys.elementsEqual([9]) && next[9]!.status == BrokerLoaded)
    for tab in Array(tabs) + [9] where tab != 3 { try release(broker, tab) }
    // The same service still opens a page after all of that.
    submit(broker, answers, 10, 1, 0, page)
    let recovered = try answers.wait(1)
    try expect(recovered.keys.elementsEqual([10]) && recovered[10]!.status == BrokerLoaded)
    try release(broker, 10)
}

private func frames(_ renderer: PageClient) throws -> (workers: Int, counts: [UInt32]?) {
    var operation: UInt64 = 0
    var reference: Data?
    var children = Set<Int32>()
    func render(_ tab: UInt64, _ lease: PageLease = PageLease(), spoil: Int? = nil) throws -> PageResult {
        operation += 1
        let id = PageOperation(tab: tab, document: tab, operation: operation)
        let call = PageCall(id: id, mode: 3, window: PageWindow(width: 1024, height: 512, offset: 0))
        var packet = call.fixture()
        if let spoil { packet[spoil] ^= 1 }
        let result = renderer.render(call, packet: packet, lease: lease)
        if result.child > 0 { try expect(children.insert(result.child).inserted) }
        return result
    }
    for round in 0..<rounds {
        for tab in tabs {
            if round == 1 && tab == 3 {
                let result = try render(tab, PageLease { $0.stop() })
                try expect(result.outcome == .stopped && result.bytes == nil)
            } else if round == 1 && tab == 5 {
                // Another version, tab, document, operation or length. The
                // service refuses each before it starts a worker.
                for field in [2, 4, 12, 20, 28] {
                    let result = try render(tab, spoil: field)
                    try expect(result.outcome == .refused && result.child == 0 && result.bytes == nil)
                }
            }
            let result = try render(tab)
            try expect(result.outcome == .accepted)
            // Only the tab, document and operation may differ.
            let body = result.bytes!.dropFirst(28)
            try expect(reference == nil || reference == Data(body))
            reference = Data(body)
        }
    }
    #if LAUNCH_COUNTS
    return (children.count, renderer.launchCounts())
    #else
    return (children.count, nil)
    #endif
}

func load() throws {
    let broker = BrokerClient()
    defer { broker.invalidate() }
    let group = DispatchGroup()
    var drawn: (workers: Int, counts: [UInt32]?) = (0, nil)
    var failure: Error?
    group.enter()
    Thread.detachNewThread {
        do { drawn = try frames(PageClient()) } catch { failure = error }
        group.leave()
    }
    try documents(broker)
    group.wait()
    if let failure { throw failure }
    try expect(drawn.workers == rounds * tabs.count + 1)
    print("Eight tabs kept separate pages through a stop, a full origin, five refusals and recovery")
    #if LAUNCH_COUNTS
    // Ask after the last release, so every worker must already be gone.
    guard let pages = drawn.counts, let opened = broker.launchCounts() else { throw Failure(line: #line) }
    let text = [pages, opened].map { $0.map(String.init).joined(separator: " ") }
    print("Launch owners counted renderer \(text[0]) and broker \(text[1])")
    #endif
}
#endif

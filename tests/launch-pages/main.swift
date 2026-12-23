import Foundation

private let client = PageClient()
private var owner: Int32?
private var children = Set<Int32>()

@discardableResult
private func check(_ call: PageCall, _ expected: PageOutcome, _ bytes: Data? = nil,
                   lease: PageLease = PageLease()) -> Data? {
    let result = client.render(call, packet: bytes ?? call.fixture(), lease: lease)
    require(result.outcome == expected, "Unexpected \(result.outcome) for operation \(call.id.operation)")
    if result.launcher > 0 {
        require(owner == nil || owner == result.launcher)
        owner = result.launcher
    }
    if result.child > 0 { require(children.insert(result.child).inserted) }
    if expected == .stopped {
        require(result.receipt == .stopped && result.child > 0 && lease.isStopped)
    }
    if expected == .refused { require(result.child == 0) }
    if expected == .failed { require(result.child > 0 && result.receipt == .failed) }
    if [.accepted, .documentFailed, .layoutFailed].contains(expected) {
        require(result.receipt == .complete && result.child > 0 && result.bytes != nil)
    } else {
        require(result.bytes == nil)
    }
    return result.bytes
}

private func exercise() {
    let scan = PageCall(2, mode: 1)
    let sheets = check(scan, .accepted, scan.fixture("<link rel=stylesheet href=a.css>"))!
    require(sheets.dropFirst(32) == Data([5, 0] + "a.css".utf8))
    check(scan, .refused)
    check(PageCall(1), .refused)
    let images = PageCall(3, mode: 2)
    let names = check(images, .accepted, images.fixture("<img style='display:none' src=x>", blocks: 2))!
    require(names.dropFirst(32) == Data([1, 0, 120]))
    let first = check(PageCall(4), .accepted)!
    require(first[46..<51] == Data("Local".utf8))
    let invalid = PageCall(5)
    check(invalid, .failed, invalid.fixture(blocks: 4))
    check(invalid, .refused)
    let denied = PageCall(6, mode: 1)
    check(denied, .documentFailed, denied.fixture("<base href=x>"))
    let overflow = PageCall(7, mode: 1)
    let links = (0...64).map { "<link rel=stylesheet href=s\($0).css>" }.joined()
    check(overflow, .layoutFailed, overflow.fixture(links))
    for n in 8...9 {
        // Close the lease only after the real service has delivered input.
        // A preclosed writer or a completed response cannot satisfy Stop.
        let lease = PageLease { $0.stop() }
        check(PageCall(UInt64(n), document: 8, height: 2048), .stopped, lease: lease)
    }
    let band = check(PageCall(11, document: 7, offset: 320), .accepted)!
    require(band[36..<40] == Data([64, 1, 0, 0]))
    for n in 12...13 {
        let call = PageCall(UInt64(n))
        check(call, .accepted, call.fixture(padding: (1 << 20) + 32 + n - 13))
    }
    let tooLarge = PageCall(14)
    check(tooLarge, .refused, tooLarge.fixture(padding: (1 << 20) + 33))
    let wrongWindow = PageCall(15, offset: 1)
    check(wrongWindow, .invalid, PageCall(15).fixture())
    let cancelled = PageLease()
    cancelled.stop()
    check(PageCall(16), .cancelled, lease: cancelled)
    let late = PageCall(17)
    let result = client.render(late, packet: late.fixture(), until: MessagePipe.now)
    require(result.outcome == .timeout && result.bytes == nil)
    check(late, .refused)
    let full = PageCall(id: PageOperation(tab: 1, document: 1, operation: 18), mode: 3,
                        window: PageWindow(width: 2048, height: 2048, offset: 0))
    let large = check(full, .accepted)!
    require(large.count >= 46 + (16 << 20))
    check(PageCall(.max), .accepted)
    check(PageCall(.max), .refused)
    print("Validated both scans, frames, typed failures, two active stops and recovery")
}

switch CommandLine.arguments.dropFirst().first {
case nil: exercise()
case "hold": holdLease()
case "paint", "loss":
    paint(loss: CommandLine.arguments[1] == "loss", bound: CommandLine.arguments.last == "--bound-raster")
case "admission": admission()
case "client": rejectedPeer(NSXPCConnectionInterrupted)
case "launcher": rejectedPeer(NSXPCConnectionCodeSigningRequirementFailure)
case "untrusted":
    check(PageCall(1), .untrusted)
    check(PageCall(2), .unavailable)
    print("Rejected tool pin and retired the connection")
default: exit(1)
}

#if LOCAL_DEVELOPMENT
import Foundation
import Security

// Only the signed test host recognizes the zero pin. There is no
// command-line role selector and neither service has a test bypass.
func callerControl() throws -> Bool {
    let app = Bundle.main.bundleURL
    var rejected: String?
    for name in ["Broker", "Launcher"] {
        let path = app.appendingPathComponent("Contents/XPCServices/\(name).xpc")
        guard let service = Bundle(url: path),
              let rule = Identity.clientRequirement(from: service),
              let leaf = service.object(forInfoDictionaryKey: "DevelopmentLeaf") as? String
        else { throw Failure(line: #line) }
        let status = Identity.verify(app, against: rule)
        if leaf == String(repeating: "0", count: 40) {
            try expect(rejected == nil && status == errSecCSReqFailed)
            rejected = name
        } else {
            try expect(status == errSecSuccess)
        }
    }
    guard let rejected else { return false }
    let driver = try PageDriver(tab: 17, width: 1024, height: 256)
    let session = driver.session
    let intent = try session.navigate("https://fixture.test/color.html")
    let open = try one(intent, EffectOpen)
    try expect(intent.count == 1)
    let receipt = try driver.submit(open)
    let effects = try session.broker(receipt)
    let terminal: [PageEffect]
    if rejected == "Broker" {
        // A broker whose caller was rejected has no confirmed connection
        // on which to release a child. Retire this driver after the check.
        try expect(receipt.status == BrokerLost && receipt.body.isEmpty && receipt.url.isEmpty)
        try expect(receipt.httpStatus == 0 && receipt.media == 0 && receipt.styleBlocks == 0)
        terminal = effects
    } else {
        try expect(receipt.status == BrokerLoaded && !receipt.body.isEmpty)
        let scan = try one(effects, EffectScan)
        try expect(effects.count == 1 && scan.record.mode == 1)
        // Run the broker's real document through the first signed scan.
        // A denied launcher must cause the healthy broker to release it.
        var observed = [PageEffect]()
        try driver.drive(effects) { observed.append($0) }
        try expect(observed.count == 3 && observed[0].record.kind == EffectScan)
        terminal = Array(observed.dropFirst())
    }
    try expect(terminal.map { Int($0.record.kind) } == [EffectCancel, EffectFail])
    for event in terminal {
        try expect(event.record.document == open.record.document && event.bytes.isEmpty)
        try expect(!event.record.can_go_back && !event.record.can_go_forward)
    }
    try expect(terminal[1].record.reason == ReasonUnavailable)
    let closed = try session.command(SessionClose)
    try expect(closed.isEmpty)
    print("\(rejected) rejected caller before commit")
    return true
}
#endif

import Foundation
import Security

func require(_ condition: Bool, _ label: String) {
    if !condition {
        fputs("Broker check failed at \(label)\n", stderr)
        exit(1)
    }
}

#if BROKER_CHECKS
final class Notice: NSObject, BrokerNotice {
    let signal = DispatchSemaphore(value: 0)
    var expected: UInt64 = 0
    func partial(_ document: UInt64) {
        if document == expected { signal.signal() }
    }
}

#endif

final class ResultBox {
    let ready = DispatchSemaphore(value: 0)
    var receipt: BrokerReceipt?
    func take() -> BrokerReceipt {
        require(ready.wait(timeout: .now() + 8) == .success, "reply deadline")
        return receipt!
    }
}

let client = BrokerClient()
#if BROKER_CHECKS
let notice = Notice()
client.notice = notice
#endif
let page = "https://fixture.test/old/start"
let mode = CommandLine.arguments.dropFirst().first ?? "normal"

func send(_ tab: UInt64, _ doc: UInt64, _ op: UInt64, _ role: UInt8, _ text: String,
          nanos: UInt64 = 7_000_000_000) -> ResultBox {
    let box = ResultBox()
    client.submit(tab: tab, document: doc, operation: op, role: role, text: Data(text.utf8),
                  until: BrokerPipe.now + nanos) { receipt in
        require(receipt.document == doc && receipt.operation == op, "identity")
        box.receipt = receipt
        box.ready.signal()
    }
    return box
}

func close(_ tab: UInt64, _ doc: UInt64) {
    let ready = DispatchSemaphore(value: 0)
    client.cancel(tab: tab, document: doc) { clean in
        require(clean, "checked close \(doc)")
        ready.signal()
    }
    require(ready.wait(timeout: .now() + 6) == .success, "cleanup deadline")
}

func loaded(_ box: ResultBox, _ media: UInt16, _ name: String) {
    guard let file = Bundle.main.resourceURL?.appendingPathComponent(name),
          let expected = try? Data(contentsOf: file) else { exit(1) }
    let receipt = box.take()
    // Nothing restricts the document, so its headers let inline scripts run.
    require(receipt.status == 0 && receipt.media == media && receipt.styleBlocks == (media == 1 ? 0x20 : 0) &&
            receipt.body == expected && receipt.url == Data("https://fixture.test/\(name)".utf8),
            "exact fixture \(name), status \(receipt.status)")
}

#if BROKER_CHECKS
func held(_ doc: UInt64, nanos: UInt64 = 7_000_000_000) -> ResultBox {
    notice.expected = doc
    let result = send(1, doc, 2, 2, "held.png", nanos: nanos)
    require(notice.signal.wait(timeout: .now() + 3) == .success, "partial read notice")
    return result
}

#endif

func run() {
    if mode == "normal" { checkReplyOwnership() }
    require(!BrokerLimits.validReply(role: 0, status: 0, http: 0, media: 1,
                                     blocks: 4, url: 1, body: 0), "unknown CSP bits")
    for length in [-1, 0, 1].map({ BrokerLimits.document + $0 }) {
        let accepted = BrokerLimits.validReply(role: 0, status: 0, http: 0, media: 1,
                                               blocks: 0, url: 1, body: length)
        require(accepted == (length <= 2 << 20), "HTML limit")
    }
    require(send(1, 1, 1, 0, page, nanos: 0).take().status == 9, "expired submission")
    let first = send(1, 1, 1, 0, page)
    if ["client", "service", "tool"].contains(mode) {
        checkMismatch(mode, first.take())
        return
    }
    loaded(first, 1, "color.html")
    #if BROKER_CHECKS
    let pid = client.servicePID
    require(pid > 0 && pid != getpid(), "broker service")
    if mode == "loss" {
        _ = held(1)
        print("held \(pid)")
        fflush(stdout)
        // The outside observer records the live child before letting this
        // caller vanish without invoking cancel, invalidate or deinit.
        guard readLine() == "exit" else { exit(1) }
        _exit(0)
    }
    require(send(1, 1, 3, 1, "color.css").take().status == 10, "skipped sequence")
    let pending = held(1)
    loaded(send(2, 2, 1, 0, page), 1, "color.html")
    loaded(send(2, 2, 2, 1, "color.css"), 2, "color.css")
    close(1, 1)
    let stopped = pending.take()
    require(stopped.status != 0 && stopped.url.isEmpty && stopped.body.isEmpty, "stopped")
    require(send(1, 1, 3, 2, "pattern.png").take().status == 10, "retired fetch")
    let omitted = send(2, 2, 3, 2, "absent.png").take()
    require(omitted.status == 6 && omitted.httpStatus == 404, "local status")
    loaded(send(2, 2, 4, 2, "pattern.png"), 3, "pattern.png")
    close(2, 2)
    loaded(send(1, 3, 1, 0, page), 1, "color.html")
    let expired = held(3, nanos: 600_000_000).take()
    require(expired.status == 9 && expired.body.isEmpty, "active expiry")
    close(1, 3)
    let policy = send(1, 4, 1, 0, "https://fixture.test/csp").take()
    require(policy.status == 0 && policy.styleBlocks == 3, "CSP receipt")
    require(send(1, 4, 2, 1, "color.css").take().status == 7, "CSP refusal")
    close(1, 4)
    require(send(1, 5, 1, 0, "https://absent.test/").take().status == 2, "DNS")
    close(1, 5)
    loaded(send(1, 6, 1, 0, page), 1, "color.html")
    close(1, 6)
    require(pid == client.servicePID, "same service")
    let beforeLaunch = send(1, 7, 1, 0, page)
    close(1, 7)
    let early = beforeLaunch.take()
    require(early.status == 10 && early.body.isEmpty, "early Stop")
    loaded(send(1, 8, 1, 0, page), 1, "color.html")
    close(1, 8)
    require(pid == client.servicePID, "early Stop recovery")
    print("Concurrent loads, Stop, expiry, CSP, DNS and same-service recovery passed")
    #else
    loaded(send(1, 1, 2, 1, "color.css"), 2, "color.css")
    close(1, 1)
    print("Packaged service without probes passed")
    #endif
}

if mode == "malformed" {
    checkMalformed()
    exit(0)
}
run()
client.invalidate()

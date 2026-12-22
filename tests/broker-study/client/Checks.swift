import Foundation

func checks(_ proxy: BrokerStudy, connection: NSXPCConnection, pid: Int32, cold: UInt64, badTool: Bool) {
    var serial: UInt64 = 0
    func expect(_ document: UInt64, _ action: Action, _ code: Status, _ file: String? = nil,
                tab: UInt64 = 7, replay: Bool = false) {
        if !replay { serial += 1 }
        let start = serial == 1 && !replay ? cold : now()
        let deadline = start + 5_000_000_000
        let ready = DispatchSemaphore(value: 0)
        let expected = serial
        proxy.exchange(tab, document, expected, action.rawValue) { owner, generation, number, status, urlSize, bodySize, source in
            require(connection.processIdentifier == pid && owner == tab && generation == document &&
                    number == expected, "obsolete receipt")
            require(status == code.rawValue, "operation \(expected) returned \(status)")
            guard let (url, body) = BrokerPayload.read(status, urlSize, bodySize, source, deadline) else {
                require(false, "invalid broker reply stream")
                return
            }
            if let file {
                // These signed fixture bytes are independent of the service's
                // reply. No returned URL or name is ever opened on disk.
                let path = Bundle.main.resourceURL!.appendingPathComponent(file)
                require(url == Data("https://fixture.test/\(file)".utf8), "final URL")
                require(body == (try? Data(contentsOf: path)), "body mismatch")
            } else {
                require(url.isEmpty && body.isEmpty, "data on failure")
            }
            ready.signal()
        }
        waitForReply(ready, deadline)
        print("operation=\(expected) status=\(code) elapsed_ns=\(now() - start)")
    }

    if badTool {
        expect(1, .page, .identity)
        return
    }
    expect(1, .page, .html, "color.html")
    expect(1, .missing, .refused, replay: true)
    expect(1, .missing, .refused, tab: 8)
    expect(0, .page, .refused, replay: true)
    // An invalid owner or generation consumes no serial. The real request must still succeed.
    expect(1, .missing, .missing, replay: true)
    expect(1, .foreign, .denied)
    expect(1, .sheet, .css, "color.css")
    expect(1, .png, .png, "pattern.png")
    expect(1, .jpeg, .jpeg, "pattern.jpg")
    expect(1, .gif, .gif, "pattern.gif")
    expect(1, .cancelRead, .cancelled)
    expect(1, .sheet, .stale)
    expect(1, .page, .stale)
    expect(2, .page, .html, "color.html")
    expect(1, .sheet, .stale)
    expect(2, .stop, .cancelled)
    expect(2, .sheet, .stale)
    expect(3, .badCertificate, .certificate)
    expect(3, .sheet, .stale)
    expect(4, .page, .html, "color.html")
    expect(4, .excess, .limit)
    expect(4, .sheet, .stale)
    expect(5, .page, .html, "color.html")
    // Stale generations use XPC calls without any more pipe traffic.
    // Exercise the last two admitted serials, then one beyond the cap.
    while serial < 30 { expect(4, .sheet, .stale) }
    expect(5, .sheet, .css, "color.css")
    expect(5, .stop, .cancelled)
    expect(6, .page, .refused)
}

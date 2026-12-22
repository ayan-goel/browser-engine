import Foundation
import Security

func now() -> UInt64 { clock_gettime_nsec_np(CLOCK_MONOTONIC) }

func require(_ condition: Bool, _ reason: String) {
    guard condition else {
        fputs("Broker study failed: \(reason)\n", stderr)
        exit(1)
    }
}

func waitForReply(_ signal: DispatchSemaphore, _ deadline: UInt64) {
    let start = now()
    require(start < deadline, "expired before wait")
    let remaining = DispatchTimeInterval.nanoseconds(Int(deadline - start))
    require(signal.wait(timeout: .now() + remaining) == .success && now() < deadline,
            "exchange timeout")
}

func run() {
    let control = CommandLine.arguments.dropFirst().first
    let cold = now()
    let connection = NSXPCConnection(serviceName: Pins.service)
    guard let pin = Identity.nestedRequirement(Pins.service) else { exit(1) }
    connection.setCodeSigningRequirement(pin)
    connection.remoteObjectInterface = NSXPCInterface(with: BrokerStudy.self)
    let probe = StopProbe()
    connection.exportedInterface = NSXPCInterface(with: BrokerProgress.self)
    connection.exportedObject = probe
    if control == "client" {
        // An interrupted handshake alone is ambiguous. First require the
        // exact signed caller mismatch against the nested service's pin.
        let url = Bundle.main.bundleURL.appendingPathComponent("Contents/XPCServices/Broker.xpc")
        guard let service = Bundle(url: url), let caller = Pins.caller(service) else { exit(1) }
        require(Identity.verify(Bundle.main.bundleURL, against: caller) == errSecCSReqFailed,
                "client control")
    } else {
        connection.interruptionHandler = { require(false, "service interrupted") }
    }
    connection.resume()
    defer { connection.invalidate() }
    let ready = DispatchSemaphore(value: 0)
    var rejection: Int?
    let proxy = connection.remoteObjectProxyWithErrorHandler { error in
        let e = error as NSError
        require(e.domain == NSCocoaErrorDomain &&
                ((control == "client" && e.code == NSXPCConnectionInterrupted) ||
                 (control == "service" && e.code == NSXPCConnectionCodeSigningRequirementFailure)),
                "unexpected XPC failure \(e.code)")
        rejection = e.code
        ready.signal()
    } as! BrokerStudy
    var pid: Int32 = 0
    proxy.start(until: cold + 5_000_000_000) { value in
        pid = value
        ready.signal()
    }
    waitForReply(ready, cold + 5_000_000_000)
    if let control, let rejection {
        print("Rejected \(control) identity (\(rejection))")
        return
    }
    require(control == nil || control == "tool", "unexpected handshake")
    require(pid > 0 && pid != getpid() && pid == connection.processIdentifier, "service PID")
    print("host=\(getpid()) service=\(pid) handshake_ns=\(now() - cold)")
    checks(proxy, probe: probe, connection: connection, pid: pid, cold: cold, badTool: control == "tool")
}

run()

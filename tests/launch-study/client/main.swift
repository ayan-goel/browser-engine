import Foundation
import Security
#if PAGE_STUDY
import AppKit
let selfTest = true
#endif

func require(_ condition: Bool, _ reason: String) {
    guard condition else {
        fputs("Study failed: \(reason)\n", stderr)
        exit(1)
    }
}

// The first operation and each identity control share the cold budget.
// Never start a second five-second wait after the handshake.
func waitForReply(_ signal: DispatchSemaphore, until deadline: UInt64, _ reason: String) {
    let now = Series.now
    require(now < deadline, reason)
    let remaining = DispatchTimeInterval.nanoseconds(Int(deadline - now))
    require(signal.wait(timeout: .now() + remaining) == .success && Series.now < deadline, reason)
}

func pagePacket(_ sequence: UInt64) throws -> Data {
    guard let packet = Series.resource(sequence, "request", Series.maxRequest),
          packet.count >= 32 else { throw ReaderChecks.Failure("Invalid signed request") }
    return packet
}

func run() throws {
    let control = CommandLine.arguments.dropFirst().first
    try FixtureFrame.checkRejections()
    let cold = Series.now
    let firstDeadline = cold + 5_000_000_000
    guard let requirement = Identity.nestedRequirement(Identity.launcher) else {
        throw ReaderChecks.Failure("Missing launcher pin")
    }
    let connection = NSXPCConnection(serviceName: Identity.launcher)
    connection.setCodeSigningRequirement(requirement)
    connection.remoteObjectInterface = NSXPCInterface(with: Study.self)
    if control == "client" {
        // A service rejecting a caller can surface only as interruption.
        // First demand a specific signing failure for the same requirement
        // on our own valid bundle. A transport error alone proves nothing.
        let url = Bundle.main.bundleURL.appendingPathComponent("Contents/XPCServices/Launcher.xpc")
        guard let service = Bundle(url: url),
              let expected = Identity.clientRequirement(from: service),
              Identity.verify(Bundle.main.bundleURL, against: expected) == errSecCSReqFailed else {
            throw ReaderChecks.Failure("Expected client signature mismatch")
        }
    } else {
        connection.interruptionHandler = { require(false, "launcher interrupted") }
    }
    connection.resume()
    defer { connection.invalidate() }
    let ready = DispatchSemaphore(value: 0)
    var rejection: Int?
    let remote = connection.remoteObjectProxyWithErrorHandler { error in
        let failure = error as NSError
        guard let control, failure.domain == NSCocoaErrorDomain,
              (control == "client" && failure.code == NSXPCConnectionInterrupted) ||
              (control == "launcher" && failure.code == NSXPCConnectionCodeSigningRequirementFailure)
        else {
            require(false, "XPC error \(error)")
            return
        }
        rejection = failure.code
        ready.signal()
    } as! Study
    let proxy = StudyClient(remote: remote)
    var launcher: Int32 = 0
    proxy.start { pid in
        launcher = pid
        ready.signal()
    }
    waitForReply(ready, until: firstDeadline, "cold timeout")
    if let control, let rejection {
        fputs("Rejected \(control) identity (\(rejection))\n", stderr)
        return
    }
    require(control == nil || control == "raster", "unexpected handshake")
    let connected = Series.now
    require(launcher > 0 && launcher != getpid() && launcher == connection.processIdentifier,
            "wrong launcher")
    if control == "raster" {
        let rejected = DispatchSemaphore(value: 0)
        let expectRejection: StudyClient.Reply = { frame, pid, spawn, child in
            require(frame.isEmpty && pid == Series.identityRefusal && spawn == 0 && child == 0,
                    "expected raster requirement failure before spawn")
            rejected.signal()
        }
        #if PAGE_PRESSURE
        proxy.render(Series.atLimit + 1, packet: try pagePacket(1), reply: expectRejection)
        #else
        proxy.measure(1, reply: expectRejection)
        #endif
        waitForReply(rejected, until: firstDeadline, "missing raster refusal")
        fputs("Rejected raster identity\n", stderr)
        return
    }
    #if PAGE_PRESSURE
    try Pressure.run(connection, proxy, launcher, firstDeadline)
    #else
    print("operation,child_pid,spawn_ns,child_ns,request_ns,cold_ns,first_total_ns")
    #if PAGE_STUDY
    var page: PageDriver?
    let presentation = try DispatchQueue.main.sync { try PresentationChecks() }
    #endif
    var seen: Set<Int32> = [launcher, getpid()]
    // Time through validation. The first render must also fit after paying
    // the full cold handshake. Never grant another five seconds on a timeout.
    func runRow(_ id: UInt64) throws {
        try checkRequests(proxy, before: id)
        let done = DispatchSemaphore(value: 0)
        var result: (Data, Int32, UInt64, UInt64)?
        let start = Series.now
        let deadline = id == 1 ? firstDeadline : start + 5_000_000_000
        let receive = { (frame: Data, pid: Int32, spawn: UInt64, child: UInt64) in
            result = (frame, pid, spawn, child)
            done.signal()
        }
        if let step = Series.page(id) {
            #if PAGE_STUDY
            if page == nil {
                let driver = try PageDriver(until: deadline)
                require(seen.insert(driver.pid).inserted, "reused broker PID")
                page = driver
            }
            guard let page else { throw ReaderChecks.Failure("Missing page owner") }
            let packet = page.packet(step.sequence, until: deadline)
            let expected = try pagePacket(step.sequence)
            require(packet == expected, "broker packet differs from signed fixture")
            #else
            let packet = try pagePacket(step.sequence)
            #endif
            proxy.render(id, packet: packet, reply: receive)
        } else {
            proxy.measure(id, reply: receive)
        }
        waitForReply(done, until: deadline, "timeout at \(id)")
        guard let (frame, pid, spawn, child) = result else { throw ReaderChecks.Failure("No reply") }
        require(pid > 0, "child failed at \(id), spawn error \(spawn)")
        require(connection.processIdentifier == launcher && seen.insert(pid).inserted,
                "missing or repeated process at \(id)")
        let stopped = id == Series.cancel || id == Series.paintStop
        require(stopped ? frame.isEmpty : Series.accepts(frame, for: id),
                "wrong output at \(id)")
        #if PAGE_STUDY
        if let step = Series.page(id) {
            guard let page else { throw ReaderChecks.Failure("Lost page owner") }
            page.accept(step.sequence, frame, launcher: remote, until: deadline)
            require(connection.processIdentifier == launcher, "launcher changed during measurement")
        }
        #endif
        let finish = Series.now
        require(finish < deadline && spawn > 0 && spawn <= child && child <= finish - start,
                "timing at \(id)")
        let startup = id == 1 ? "\(connected - cold),\(finish - cold)" : ","
        print("\(id),\(pid),\(spawn),\(child),\(finish - start),\(startup)")
    }
    for id in 1...Series.lastPage { try runRow(id) }
    #if PAGE_STUDY
    guard let page else { throw ReaderChecks.Failure("No completed page") }
    let display = try page.presentation()
    page.report.host.sampleHeap()
    try DispatchQueue.main.sync { try presentation.finish(display) }
    page.report.finish()
    #endif
    let excess = DispatchSemaphore(value: 0)
    proxy.measure(Series.overLimit) { frame, pid, error, child in
        require(pid == 0 && frame.isEmpty && error == UInt64(EMSGSIZE) && child == 0,
                "oversize request reached a child")
        excess.signal()
    }
    require(excess.wait(timeout: .now() + 5) == .success, "missing oversize refusal")
    checkRefusedRow(proxy, Series.recovery)
    // Keep the new first-tab controls outside page accounting. A stop
    // cannot start its own replacement or make a duplicate eligible.
    checkRefusedRow(proxy, Series.paintRecovery)
    try runRow(Series.paintStop)
    checkRefusedRow(proxy, Series.paintStop)
    try runRow(Series.paintRecovery)
    checkRefusedRow(proxy, Series.paintRecovery)
    fputs("Stopped partial paint with no frame and verified explicit recovery\n", stderr)
    #if PAGE_STUDY
    try TabRecovery.run(TabLauncher(connection: connection, remote: remote, pid: launcher), seen: &seen)
    #endif
    #endif
}

func exercise() {
    do {
        try run()
    } catch {
        require(false, "\(error)")
    }
}

#if PAGE_STUDY && !PAGE_PRESSURE
// Keep AppKit available while the signed services run. All exercise windows
// remain unordered, with no activation, profile or user session restoration.
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
DispatchQueue.global(qos: .userInitiated).async {
    exercise()
    exit(EXIT_SUCCESS)
}
app.run()
#else
exercise()
#endif

import Foundation

func require(_ condition: Bool, _ reason: String) {
    guard condition else {
        fputs("Study failed: \(reason)\n", stderr)
        exit(1)
    }
}

func run() throws {
    try FixtureFrame.checkRejections()
    let cold = Series.now
    let connection = NSXPCConnection(serviceName: "local.browser-engine.launch-study.launcher")
    connection.remoteObjectInterface = NSXPCInterface(with: Study.self)
    connection.interruptionHandler = { require(false, "launcher interrupted") }
    connection.resume()
    defer { connection.invalidate() }
    let proxy = connection.remoteObjectProxyWithErrorHandler { error in
        require(false, "XPC error \(error)")
    } as! Study
    let ready = DispatchSemaphore(value: 0)
    var launcher: Int32 = 0
    proxy.start { pid in
        launcher = pid
        ready.signal()
    }
    require(ready.wait(timeout: .now() + 5) == .success, "cold timeout")
    let connected = Series.now
    require(launcher > 0 && launcher != getpid() && launcher == connection.processIdentifier,
            "wrong launcher")
    print("operation,child_pid,spawn_ns,child_ns,request_ns,cold_ns,first_total_ns")
    var seen: Set<Int32> = [launcher, getpid()]
    // Time through validation. The first render must also fit after paying
    // the full cold handshake. Never grant another five seconds on a timeout.
    for id in 1...Series.atLimit {
        let done = DispatchSemaphore(value: 0)
        var result: (Data, Int32, UInt64, UInt64)?
        let start = Series.now
        let deadline = (id == 1 ? cold : start) + 5_000_000_000
        proxy.measure(id) { frame, pid, spawn, child in
            result = (frame, pid, spawn, child)
            done.signal()
        }
        let now = Series.now
        require(now < deadline, "expired before wait at \(id)")
        let remaining = DispatchTimeInterval.nanoseconds(Int(deadline - now))
        require(done.wait(timeout: .now() + remaining) == .success, "timeout at \(id)")
        guard let (frame, pid, spawn, child) = result else { throw ReaderChecks.Failure("No reply") }
        require(pid > 0, "child failed at \(id), spawn error \(spawn)")
        require(connection.processIdentifier == launcher && seen.insert(pid).inserted,
                "missing or repeated process at \(id)")
        require(id == Series.cancel ? frame.isEmpty : FixtureFrame.accepts(frame, for: id),
                "wrong output at \(id)")
        let finish = Series.now
        require(finish < deadline && spawn > 0 && spawn <= child && child <= finish - start,
                "timing at \(id)")
        let startup = id == 1 ? "\(connected - cold),\(finish - cold)" : ","
        print("\(id),\(pid),\(spawn),\(child),\(finish - start),\(startup)")
    }
    let excess = DispatchSemaphore(value: 0)
    proxy.measure(Series.overLimit) { frame, pid, error, child in
        require(pid == 0 && frame.isEmpty && error == UInt64(EMSGSIZE) && child == 0,
                "oversize request reached a child")
        excess.signal()
    }
    require(excess.wait(timeout: .now() + 5) == .success, "missing oversize refusal")
    let refused = DispatchSemaphore(value: 0)
    proxy.measure(Series.recovery) { frame, pid, _, _ in
        require(pid == 0 && frame.isEmpty, "duplicate accepted")
        refused.signal()
    }
    require(refused.wait(timeout: .now() + 5) == .success, "missing refusal")
}

do {
    try run()
} catch {
    require(false, "\(error)")
}

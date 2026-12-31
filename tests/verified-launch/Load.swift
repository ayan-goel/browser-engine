import Foundation

// Pages of several tabs at once, above what the serial service would allow,
// beside the broker's full pool. One spinning and one oversized worker run
// among them and must cost only themselves.
func storm() {
    let reference = render(RasterCase(name: "reference"), Confirmation(Rule.sealed.text(.raster))).bytes!
    let before = dup(STDIN_FILENO)
    close(before)
    let group = DispatchGroup()
    let lock = NSLock()
    var complete = 0, stopped = 0, limited = 0

    func worker(_ body: @escaping () -> Void) {
        group.enter()
        Thread.detachNewThread { body(); group.leave() }
    }
    for tab in 0..<4 {
        worker {
            for turn in 0..<6 {
                let lease = Pipe()
                let stop = turn == tab
                let trial = RasterCase(name: "storm", operation: UInt64(100 + tab * 10 + turn))
                let result = render(trial, Confirmation(Rule.sealed.text(.raster)), lease: lease) { _ in
                    if stop { try! lease.fileHandleForWriting.close() }
                }
                withExtendedLifetime(lease) {}
                if stop {
                    guard result.receipt == 2, result.bytes == nil else { fatal("stop under load") }
                } else {
                    // Only the operation number may differ between frames.
                    guard let bytes = result.bytes, bytes.dropFirst(28) == reference.dropFirst(28)
                    else { fatal("frame under load \(result.receipt)") }
                }
                lock.withLock { if stop { stopped += 1 } else { complete += 1 } }
            }
        }
    }
    for operation: UInt64 in [43, 44] {
        worker {
            let trial = RasterCase(name: "limit", tool: "FaultyRaster", rule: .faults, operation: operation,
                                   wait: longest)
            let result = render(trial, Confirmation(Rule.faults.text(.raster)))
            guard result.receipt == 6, result.bytes == nil else { fatal("limit under load") }
            lock.withLock { limited += 1 }
        }
    }
    let documents = folder.path.withCString { broker_study("storm", $0) }
    group.wait()
    guard documents == 0 else { fatal("broker storm") }
    let after = dup(STDIN_FILENO)
    close(after)
    let childless = waitpid(-1, nil, WNOHANG) == -1 && errno == ECHILD
    say("storm raster \(complete) \(stopped) \(limited) \(childless) \(after - before)")
}

func latency() {
    // The debug interpreter takes far longer per page. Bound the time and
    // print the count, since these numbers describe and never judge.
    let end = MessagePipe.now + 20_000_000_000
    var held = [UInt64](), whole = [UInt64]()
    for sample in 0...150 where sample < 20 || MessagePipe.now < end {
        let begin = MessagePipe.now
        var checked: UInt64 = 0
        let check = Confirmation(Rule.sealed.text(.raster))
        let result = render(RasterCase(name: "latency", operation: UInt64(200 + sample)), check) { _ in
            checked = MessagePipe.now
        }
        guard result.bytes != nil else { fatal("latency frame") }
        // The first launch also maps the tool from disk.
        if sample > 0 {
            held.append((checked - begin) / 1000)
            whole.append((MessagePipe.now - begin) / 1000)
        }
    }
    for (name, values) in [("raster-sent", held.sorted()), ("raster-whole", whole.sorted())] {
        say("latency \(name) \(values[values.count / 2]) \(values[values.count * 95 / 100]) \(values.last!) \(values.count)")
    }
}

// The harness kills the holder of standard input, then this owner must stop
// the busy worker. A duplicate meets the owner's descriptor rules.
func callerLoss() {
    let lease = dup(STDIN_FILENO)
    let trial = RasterCase(name: "caller", tool: "FaultyRaster", rule: .faults, operation: 43)
    let id = PageOperation(tab: 1, document: 40, operation: 43)
    let packet = PageCall(id: id, mode: 3, window: PageWindow(width: 32, height: 32, offset: 0)).fixture()
    let check = Confirmation(trial.rule.text(.raster))
    let run = packet.withUnsafeBytes { raw in
        page_launch_confirmed(folder.appendingPathComponent(trial.tool).path,
                              RenderJob(tab: 1, document: 40, request: 43, mode: 3),
                              raw.bindMemory(to: UInt8.self).baseAddress, packet.count,
                              MessagePipe.now + trial.wait, lease, {
            guard resists(check.pid) else { fatal("SIGTERM ended the worker") }
            say("busy \(check.pid)")
        }, { check.check($0) })
    }
    say("caller-loss \(run.receipt) \(run.bytes == nil)")
}

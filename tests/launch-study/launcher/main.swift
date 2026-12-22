import Foundation
import Security

final class Launcher: NSObject, NSXPCListenerDelegate, Study {
    private var owner: NSXPCConnection?
    private let marker = Marker()
    private var next: UInt64 = 0

    #if PAGE_STUDY
    private var spare: Bool { Bundle.main.bundleIdentifier == TabRaster.spare }

    func reloadTab(_ id: UInt64, reply: @escaping WireReply) {
        guard id == next, let row = TabRaster(rawValue: id),
              spare == (row == .replacement), let packet = row.packet("request"),
              let size = Series.resource(3, "size", 8),
              let length = Int(String(decoding: size, as: UTF8.self)),
              (36...Series.maxReply).contains(length) else {
            reply(nil, 0, 0, 0, 0)
            return
        }
        let job = RenderJob(tab: 3, document: row.generation, request: row.generation, mode: 2)
        let stop = row == .loadingExit ? ExpectEarlyExit : RunNormally
        launch(id, job: job, request: packet, expected: length, stop: stop, reply: reply)
    }

    func retireIdleLauncher() {
        // Only this service may exit, once the caller has the checked frame.
        // Every disposable child has already been reaped by the serial owner.
        guard !spare, next == TabRaster.replacement.rawValue else { return }
        _exit(0)
    }

    private var meter: PageMeter?
    private var childCPU = 0
    private var childRSS = 0
    private var measured = 0

    #if PAGE_PRESSURE
    // Only a final, explicit stop can terminate the two-scan path. Burn
    // the raster slot and require cleanup before releasing either reading.
    func stopScans(reply: @escaping PageUsageReply) {
        guard let meter, next == Series.lastPage, measured == 2, marker.remove() else {
            reply(0, 0, 0, 0, 0)
            return
        }
        next = UInt64.max
        self.meter = nil
        meter.send(ProcessUsage(cpu: childCPU, rss: childRSS), reply: reply)
    }
    #endif

    func pageUsage(reply: @escaping PageUsageReply) {
        guard let meter, next == Series.overLimit, measured == 3 else {
            reply(0, 0, 0, 0, 0)
            return
        }
        self.meter = nil
        meter.send(ProcessUsage(cpu: childCPU, rss: childRSS), reply: reply)
    }
    #endif

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection connection: NSXPCConnection) -> Bool {
        guard owner == nil, let requirement = Identity.clientRequirement(from: .main) else { return false }
        // Service listeners cannot enforce a listener-wide requirement.
        // Bind each incoming message before dispatching even the handshake.
        connection.setCodeSigningRequirement(requirement)
        owner = connection
        connection.exportedInterface = NSXPCInterface(with: Study.self)
        connection.exportedObject = self
        // An invalidated connection has no further deliveries. End the
        // test-only launcher after its serial work has returned.
        connection.invalidationHandler = { [marker] in
            _ = marker.remove()
            _exit(0)
        }
        connection.resume()
        return true
    }

    func start(reply: @escaping (Int32) -> Void) {
        // The signed study supplies the same test endpoints used by the
        // control and child. A failed or inconclusive check ends admission.
        guard next == 0,
              let root = Bundle.main.object(forInfoDictionaryKey: "AccessRoot") as? String,
              let raw = Bundle.main.object(forInfoDictionaryKey: "AccessPort") as? String,
              let port = UInt16(raw),
              let attempts = AccessChecks.attempts(root, port: port),
              AccessChecks.denied(attempts) else { reply(0); return }
        #if PAGE_PRESSURE
        // The paired study starts directly at the document and seals a
        // separate marker UUID into each worker before either client runs.
        guard marker.create() else { reply(0); return }
        meter = PageMeter(fromLaunch: true)
        next = Series.atLimit + 1
        #elseif PAGE_STUDY
        next = spare ? TabRaster.replacement.rawValue : 1
        #else
        next = 1
        #endif
        reply(getpid())
    }

    func measure(_ id: UInt64, reply: @escaping WireReply) {
        guard id > 0, id == next, id <= Series.paintRecovery, Series.page(id) == nil else {
            reply(nil, 0, 0, 0, 0)
            return
        }
        let job = RenderJob(tab: 1, document: id, request: id, mode: 2)
        let stop = id == Series.cancel ? StopBeforeInput :
            id == Series.paintStop ? StopDuringPaint : RunNormally
        launch(id, job: job, request: Series.request(id), expected: 36 + 320 * 240 * 4 + 30,
               stop: stop, reply: reply)
    }

    func render(_ id: UInt64, source: FileHandle?, count: Int, reply: @escaping WireReply) {
        guard id == next, let step = Series.page(id) else {
            reply(nil, 0, Series.packetRefusal, UInt64(EINVAL), 0)
            return
        }
        // Reject even a missing pipe on the size path before attempting
        // to read it. Only a signed reference determines the allocation.
        guard (32...Series.maxRequest).contains(count) else {
            reply(nil, 0, Series.packetRefusal, UInt64(EMSGSIZE), 0)
            return
        }
        // INVARIANT: Only the exact signed bytes for this row may reach
        // the tool. The packet cannot select its role, IDs or reply size.
        guard let reference = Series.resource(step.sequence, "request", Series.maxRequest),
              count == reference.count,
              let packet = MessagePipe.read(source, count: count, limit: reference.count),
              packet == reference else {
            reply(nil, 0, Series.packetRefusal, UInt64(EBADMSG), 0)
            return
        }
        guard let size = Series.resource(step.sequence, "size", 8),
              let length = Int(String(decoding: size, as: UTF8.self)),
              (32...Series.maxReply).contains(length) else {
            reply(nil, 0, 0, 0, 0)
            return
        }
        let job = RenderJob(tab: 2, document: 1, request: step.sequence, mode: step.mode)
        launch(id, job: job, request: packet, expected: length, reply: reply)
    }

    private func launch(_ id: UInt64, job: RenderJob, request: Data, expected: Int,
                        stop: StopPoint = RunNormally, reply: WireReply) {
        // The sole connection dispatches these methods serially. Refusals
        // leave the row pending, but an admitted launch consumes it on failure.
        next += 1
        var frame = Data(count: expected)
        // INVARIANT: Verify the same fixed path passed to spawn every time.
        // The private test bundle must remain unchanged through execution.
        let tool = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/Raster")
        guard let requirement = Identity.nestedRequirement(Identity.raster) else {
            reply(nil, 0, 0, 0, 0)
            return
        }
        let status = Identity.verify(tool, against: requirement)
        guard status == errSecSuccess else {
            reply(nil, 0, status == errSecCSReqFailed ? Series.identityRefusal : 0, 0, 0)
            return
        }
        let sample = request.withUnsafeBytes { input in
            frame.withUnsafeMutableBytes { output in
                run_child(tool.path, job, stop, input.baseAddress, input.count,
                          output.baseAddress, output.count)
            }
        }
        guard sample.pid > 0 else {
            reply(nil, 0, 0, UInt64(sample.spawn_error), 0)
            return
        }
        if (id == Series.atLimit && !marker.create()) ||
            (id == Series.lastPage && !marker.remove()) {
            reply(nil, 0, 0, 0, 0)
            return
        }
        #if PAGE_STUDY
        if id == Series.atLimit { meter = PageMeter() }
        if Series.page(id) != nil {
            // Only these three serial children belong to the page. Sum
            // their CPU but keep the largest peak since each is reaped first.
            guard (1...3_000_000).contains(sample.cpu_us), let meter else {
                reply(nil, 0, 0, 0, 0)
                return
            }
            childCPU += sample.cpu_us
            childRSS = max(childRSS, sample.peak_bytes)
            measured += 1
            meter.sampleHeap()
        }
        #endif
        let data = stop == RunNormally ? frame : Data()
        reply(MessagePipe.send(data), data.count, sample.pid, sample.spawn_ns, sample.child_ns)
    }
}

let launcher = Launcher()
let listener = NSXPCListener.service()
listener.delegate = launcher
listener.resume()

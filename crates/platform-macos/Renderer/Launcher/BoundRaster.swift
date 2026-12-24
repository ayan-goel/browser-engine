import Darwin
import Foundation

// INVARIANT: The serial v4 service launches no other children. Foundation
// owns the wait. A second waiter or concurrent child invalidates accounting.
final class BoundRaster {
    private let helper: BoundHelper
    private let process = Process()
    private let finished = DispatchGroup()
    private var baseline = rusage()

    init(tool: URL) throws {
        helper = try BoundHelper(tool, identifier: Identity.raster, key: "NestedCDHash")
    }

    func launch(_ job: RenderJob, _ packet: UnsafePointer<UInt8>, _ count: Int, _ deadline: UInt64,
                _ caller: Int32, sent: @escaping () -> Void) -> PageRun {
        page_exchange(job, packet, count, deadline, caller, sent, { _, ends, mode in
            self.start(job, ends.input, ends.output, String(cString: mode!), deadline)
        }, { transfer, complete in
            self.finish(transfer!, complete).rawValue
        })
    }

    private func start(_ job: RenderJob, _ input: Int32, _ output: Int32, _ mode: String,
                       _ deadline: UInt64) -> pid_t {
        guard let errors = FileHandle(forWritingAtPath: "/dev/null"),
              getrusage(RUSAGE_CHILDREN, &baseline) == 0 else { return 0 }
        process.arguments = [String(job.tab), String(job.document), String(job.request), mode]
        process.currentDirectoryURL = URL(fileURLWithPath: "/")
        process.environment = [:]
        // C closes the borrowed ends immediately after run, including on
        // refusal. Foundation must never close a recycled descriptor later.
        process.standardInput = FileHandle(fileDescriptor: input, closeOnDealloc: false)
        process.standardOutput = FileHandle(fileDescriptor: output, closeOnDealloc: false)
        process.standardError = errors
        guard MessagePipe.now < deadline else { return 0 }
        finished.enter()
        process.terminationHandler = { [finished] _ in finished.leave() }
        do {
            try helper.run(process)
            return process.processIdentifier
        } catch {
            // No alternate spawn, even if the OS reports a transient error.
            finished.leave()
            return -1
        }
    }

    func whenTerminated(_ action: @escaping @Sendable () -> Void) {
        // A failed cancellation spends admission. Keep ownership through
        // client invalidation, even when cleanup outlasts the call.
        finished.notify(queue: .global(), execute: action)
    }

    private func finish(_ transfer: UnsafeMutablePointer<Transfer>, _ complete: Bool) -> PageReceipt {
        var requested = false
        while finished.wait(timeout: .now()) != .success {
            if !complete || !active(transfer) {
                // Only Foundation can signal the child without racing its
                // own reap. SIGTERM can be ignored. Keep the owner and retire
                // the connection if termination cannot be confirmed.
                process.terminate()
                requested = true
                // This grace bounds synchronous cleanup only. It never
                // extends the caller's absolute publication deadline.
                guard finished.wait(timeout: .now() + .milliseconds(250)) == .success else {
                    return .unconfirmed
                }
                break
            }
            if finished.wait(timeout: .now() + .microseconds(500)) == .success { break }
        }

        guard process.terminationReason == .exit ||
            (requested && process.terminationReason == .uncaughtSignal && process.terminationStatus == SIGTERM)
        else {
            // A launch constraint failure can arrive asynchronously as a
            // signal. Never reuse the service after an unexplained signal.
            return .unconfirmed
        }
        var end = rusage()
        guard getrusage(RUSAGE_CHILDREN, &end) == 0, Self.acceptsUsage(baseline, end) else {
            return .unconfirmed
        }
        guard MessagePipe.now < transfer.pointee.deadline else { return .failed }
        if process.terminationReason == .uncaughtSignal {
            return transfer.pointee.stopped ? .stopped : .failed
        }
        return !requested && complete && process.terminationStatus == 0 && active(transfer)
            ? .complete : .failed
    }

    static func acceptsUsage(_ baseline: rusage, _ end: rusage) -> Bool {
        // CPU adds across reaped children. Peak RSS is a high-water mark,
        // so subtracting it could hide an over-budget child after a large one.
        let user = micros(end.ru_utime) - micros(baseline.ru_utime)
        let system = micros(end.ru_stime) - micros(baseline.ru_stime)
        var sample = Measurement()
        sample.cpu_us = user + system
        sample.peak_bytes = end.ru_maxrss
        return user >= 0 && system >= 0 && sample.cpu_us > 0 &&
            end.ru_maxrss >= baseline.ru_maxrss && within_budget(&sample)
    }

    private static func micros(_ value: timeval) -> Int {
        value.tv_sec * 1_000_000 + Int(value.tv_usec)
    }
}

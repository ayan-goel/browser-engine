import AppKit

/// Longest gap between turns of the main queue. AppKit input, layout and
/// drawing share this queue, so a gap is time the shell could not respond.
@MainActor
final class Pulse {
    private var timer: DispatchSourceTimer?
    private var last = DispatchTime.now()
    private(set) var longest = 0.0
    private var activity: NSObjectProtocol?

    func start() {
        // Unordered windows make this process eligible for App Nap, which
        // batches timers. A visible browser is not, so opt out the same way.
        activity = ProcessInfo.processInfo.beginActivity(
            options: [.userInitiated, .latencyCritical], reason: "Measure input delay")
        last = .now()
        let timer = DispatchSource.makeTimerSource(queue: .main)
        timer.schedule(deadline: .now(), repeating: .milliseconds(2), leeway: .nanoseconds(0))
        timer.setEventHandler { [unowned self] in MainActor.assumeIsolated { mark() } }
        timer.resume()
        self.timer = timer
    }

    private func mark() {
        let now = DispatchTime.now()
        let gap = Double(now.uptimeNanoseconds - last.uptimeNanoseconds) / 1e6
        longest = max(longest, gap)
        last = now
    }

    func stop() -> Double {
        mark()
        timer?.cancel()
        timer = nil
        activity.map(ProcessInfo.processInfo.endActivity)
        return longest
    }
}

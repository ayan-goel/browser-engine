import Foundation

/// Drives one page from its text in memory. Knows nothing about files.
@MainActor
final class LocalRun {
    enum State: Equatable { case idle, starting, live, stopping, stopped, failed(String) }

    private(set) var state = State.idle { didSet { onChange() } }
    private(set) var errors = 0
    private(set) var editing = false
    private(set) var content = 0
    private(set) var frame: (pixels: Data, view: LocalRequest.View)?
    var onChange: () -> Void = {}

    private let text: Data
    private let service: LocalService
    private var pipe: WorkerPipe?
    private var reason: String?
    private var view = LocalRequest.View()
    private var shown = LocalRequest.View()
    private var events: [LocalRequest] = []
    private var busy = false
    private var began = DispatchTime.now()
    private var timer: DispatchWorkItem?
    private var due = false

    init(text: Data, service: LocalService) {
        self.text = text
        self.service = service
    }

    var isActive: Bool { state == .starting || state == .live || state == .stopping }

    /// Every start is a person's action. Nothing restarts a page by itself.
    func start(view: LocalRequest.View) async {
        guard !isActive else { return }
        (errors, editing, reason, events, frame, due) = (0, false, nil, [], nil, false)
        self.view = view
        state = .starting
        guard let pipe = await service.start(ended: { [weak self] in self?.end($0) }) else {
            state = .failed(LocalRun.describe(LocalStatus.untrusted))
            return
        }
        self.pipe = pipe
        // Stop may have arrived while an earlier run was still ending.
        guard state == .starting else { return service.stop(pipe.document) }
        do {
            // INVARIANT: the worker proves its sandbox before this returns.
            // Only then does any page text leave this process.
            try await pipe.awaitReady()
            guard state == .starting else { return }
            began = .now()
            await exchange(LocalRequest(action: .open, body: text))
        } catch { fail(error) }
    }

    func stop() {
        guard state == .starting || state == .live else { return }
        state = .stopping
        cancelTimer()
        if let pipe { service.stop(pipe.document) }
    }

    func show(_ view: LocalRequest.View) {
        self.view = view
        advance()
    }

    /// Queue a click or typed text. Drop input beyond a short backlog, since
    /// late events would land on a page the person no longer sees.
    func send(_ request: LocalRequest) {
        guard state == .live, events.count < 16 else { return }
        events.append(request)
        advance()
    }

    private func advance() {
        guard state == .live, !busy else { return }
        let next: LocalRequest
        if !events.isEmpty { next = events.removeFirst() }
        else if view != shown { next = LocalRequest(action: .view) }
        else if due { next = LocalRequest(action: .turn) }
        else { return }
        Task { await exchange(next) }
        busy = true
    }

    private func exchange(_ request: LocalRequest) async {
        guard let pipe else { return }
        busy = true
        cancelTimer()
        let view = self.view
        let elapsed = (DispatchTime.now().uptimeNanoseconds - began.uptimeNanoseconds) / 1_000_000
        do {
            let clock = UInt32(clamping: elapsed)
            let (reply, pixels) = try await pipe.exchange(request, view: view, clock: clock)
            busy = false
            // A frame that arrives after Stop must not replace the page.
            guard self.pipe === pipe, state == .starting || state == .live else { return }
            shown = view
            if let pixels { frame = (pixels, view) }
            errors += reply.errors
            editing = reply.editing
            content = reply.content
            state = .live
            if let wait = reply.wait { arm(wait) }
            advance()
        } catch {
            busy = false
            if self.pipe === pipe { fail(error) }
        }
    }

    private func arm(_ wait: UInt32) {
        let item = DispatchWorkItem { [weak self] in
            self?.due = true
            self?.advance()
        }
        timer = item
        // Browsers also hold nested timers to about this shortest interval.
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(Int(max(4, wait))), execute: item)
    }

    private func cancelTimer() {
        timer?.cancel()
        timer = nil
        due = false
    }

    private func fail(_ error: Error) {
        guard state == .starting || state == .live else { return }
        // A closed pipe means the worker left by itself. Its own status
        // explains more than the pipe can, so wait for that instead.
        switch error as? WorkerPipe.Failure {
        case .late: reason = "The page took too long to respond."
        case .malformed: reason = "The page's process sent an invalid reply."
        default: break
        }
        cancelTimer()
        if let pipe { service.stop(pipe.document) }
    }

    /// The service has reaped the worker, or never started it.
    private func end(_ status: Int32) {
        cancelTimer()
        pipe?.close()
        pipe = nil
        events = []
        editing = false
        state = state == .stopping ? .stopped : .failed(reason ?? LocalRun.describe(status))
    }

    static func describe(_ status: Int32) -> String {
        switch status {
        case 10, 17: return "A script on the page ran for too long."
        case 11: return "A script on the page called itself too deeply."
        case 12, 16: return "The page used too much memory."
        case 13: return "The page queued more than 1,000 jobs."
        case 14: return "The page used more than 1,000 timers."
        case 18: return "The page is too large or complex to draw."
        case 20: return "The sandbox could not be verified, so the page did not run."
        case LocalStatus.untrusted: return "The page helper is missing or was changed, so the page did not run."
        case LocalStatus.refused: return "The page helper stopped."
        case -SIGXCPU: return "The page used its full minute of processor time."
        default: return "The page's process ended unexpectedly."
        }
    }
}

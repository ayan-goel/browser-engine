import Foundation
#if PACKAGED_RENDERER
import CoreGraphics
#endif

// INVARIANT: Only the queue transfers this single-owner handle. Preparation
// finishes before main-actor delivery and the worker never receives a session.
final class ReaderJobHandle: @unchecked Sendable {
    #if NAVIGATION_PROBE
    // Bind the response before handoff so a delayed job cannot consume a
    // later request's control. The worker never reads this field.
    @MainActor var reply: FixtureReply?
    #endif
    #if PACKAGED_RENDERER
    // Written only before handoff and by the preparing task. Reading
    // the result requires joining that task before main-actor delivery.
    var lease: RenderLease?
    var verifiedImage: CGImage?
    #endif
    let pointer: OpaquePointer
    init(_ pointer: OpaquePointer) { self.pointer = pointer }
    deinit { reader_job_free(pointer) }
}

@MainActor
final class ReaderQueue {
    private struct Request {
        weak var page: ReaderPage?
        let job: ReaderJobHandle
        let finished = DispatchGroup()
        #if HOST_PROBE
        let fixture: FixtureLifetime?
        #endif
    }

    #if HOST_PROBE
    var nextFixture: FixtureLifetime?
    #endif
    private var waiting: [Request] = []
    private var running = 0
    // Self-tests suspend delivery after real preparation without sleeping
    // or blocking the main thread. A suspended job still occupies its slot.
    var beforeDelivery: (() async -> Void)?

    func removeWaiting(for page: ReaderPage) {
        waiting.removeAll { request in
            guard request.page == nil || request.page === page else { return false }
            request.finished.leave()
            return true
        }
    }

    func submit(_ job: ReaderJobHandle, for page: ReaderPage) -> DispatchGroup {
        removeWaiting(for: page)
        #if HOST_PROBE
        let request = Request(page: page, job: job, fixture: nextFixture)
        nextFixture = nil
        #else
        let request = Request(page: page, job: job)
        #endif
        request.finished.enter()
        // Keep one queued intent per tab. At capacity fail this ticket now,
        // without evicting another tab's work or accumulating dispatch blocks.
        if waiting.count == 16 {
            page.deliver(job)
            request.finished.leave()
        } else {
            waiting.append(request)
            startNext()
        }
        return request.finished
    }

    private func startNext() {
        // A second slot permits replacement while obsolete work finishes.
        // Count prepared results awaiting delivery against the same bound.
        guard running < 2, !waiting.isEmpty else { return }
        let request = waiting.removeFirst()
        running += 1
        #if HOST_PROBE
        let fixture = request.fixture
        #endif
        Task { [beforeDelivery] in
            await Task.detached(priority: .userInitiated) { [job = request.job] in
                precondition(!Thread.isMainThread)
                #if HOST_PROBE
                if let fixture, await !fixture.admit() { return }
                #endif
                #if PACKAGED_RENDERER
                if let lease = job.lease {
                    // Deliver an unprepared job on failure. Rust retains
                    // the old page without a local fallback for this read.
                    guard let pixels = lease.session.read(lease),
                          let image = ReaderBridge.image(bytes: pixels, width: 1024, height: 1800)
                    else { return }
                    job.verifiedImage = image
                }
                #endif
                reader_prepare(job.pointer)
            }.value
            await beforeDelivery?()
            request.page?.deliver(request.job)
            #if HOST_PROBE
            fixture?.watch(request.page, delivery: request.finished)
            #endif
            request.finished.leave()
            running -= 1
            startNext()
        }
    }
}

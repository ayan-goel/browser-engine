import Foundation

// Drive one controlled tab off-main. The broker and renderer each keep
// their own pinned connection and never receive the other service's pipes.
final class PageDriver {
    let session: PageSession
    private let broker = BrokerClient()
    private let renderer = PageClient()
    private var owned: UInt64?
    private var healthy = true

    init(tab: UInt64, width: UInt16, height: UInt16) throws {
        guard let counter = session_launcher_new(0) else { throw PageFailure.session }
        defer { session_launcher_free(counter) }
        session = try PageSession(tab: tab, width: width, height: height, counter: counter)
    }

    deinit { broker.invalidate() }

    private func awaitResult(_ done: DispatchSemaphore, _ deadline: UInt64) throws {
        let now = BrokerPipe.now
        guard now < deadline, done.wait(timeout: .now() + .nanoseconds(Int(deadline - now))) == .success,
              BrokerPipe.now < deadline else {
            healthy = false
            broker.invalidate()
            throw PageFailure.deadline
        }
    }

    func submit(_ effect: PageEffect) throws -> BrokerReceipt {
        let record = effect.record
        if record.kind == EffectOpen {
            guard owned == nil else { throw PageFailure.operation }
            owned = record.document
        }
        guard healthy, owned == record.document else { throw PageFailure.operation }
        let done = DispatchSemaphore(value: 0)
        let deadline = BrokerPipe.now + BrokerLimits.exchange
        var answer: BrokerReceipt?
        broker.submit(tab: session.tab, document: record.document, operation: record.operation,
                      role: record.role, text: effect.text, until: deadline) {
            answer = $0
            done.signal()
        }
        try awaitResult(done, deadline)
        guard let answer, answer.document == record.document, answer.operation == record.operation
        else { throw PageFailure.operation }
        return answer
    }

    private func release(_ document: UInt64) throws {
        guard owned == document else { return }
        // A completed fetch list needs no idle child. Release the slot
        // before publishing any pixels. Refuse reuse on uncertain cleanup.
        healthy = false
        let done = DispatchSemaphore(value: 0)
        let deadline = BrokerPipe.now + PageChannel.duration
        var confirmed = false
        broker.cancel(tab: session.tab, document: document) { clean in
            confirmed = clean
            done.signal()
        }
        try awaitResult(done, deadline)
        guard confirmed else { throw PageFailure.cleanup }
        owned = nil
        healthy = true
    }

    func drive(_ initial: [PageEffect], observe: (PageEffect) throws -> Void) throws {
        guard !Thread.isMainThread, healthy else { throw PageFailure.operation }
        var pending = initial
        while !pending.isEmpty {
            let effects = pending
            pending.removeAll()
            for effect in effects {
                let step = effect.record
                try observe(effect)
                switch Int(step.kind) {
                case EffectCancel:
                    try release(step.document)
                case EffectOpen, EffectFetch:
                    guard pending.isEmpty else { throw PageFailure.operation }
                    pending = try session.broker(submit(effect))
                case EffectScan, EffectRaster:
                    guard pending.isEmpty else { throw PageFailure.operation }
                    if step.kind == EffectRaster { try release(step.document) }
                    let call = PageCall(id: PageOperation(tab: session.tab, document: step.document,
                                                          operation: step.operation),
                                        mode: UInt32(step.mode),
                                        window: PageWindow(width: step.width, height: step.height,
                                                           offset: step.offset), left: step.left)
                    let result = renderer.render(call, packet: effect.bytes)
                    pending = try session.render(step, result)
                case EffectCommit, EffectShow, EffectDiscard, EffectMove, EffectOmit, EffectFail: break
                default: throw PageFailure.output
                }
            }
        }
    }
}

import AppKit

/// Joins one tab to a page session. The bundled reader keeps its own
/// document and stays in charge of every address that is not public HTTPS.
///
/// The session runs on the main thread, so Stop, Close and a new address
/// take effect before any answer that is still on its way (ADR 244).
@MainActor
final class LiveTab {
    private weak var page: ReaderPage?
    private let hub: LiveHub
    private var session: PageSession?
    private(set) var shown: LivePage?
    /// Counts frames that changed the visible page, for its miniature.
    private(set) var drawn = 0
    private var pending: String?
    private var failure: LiveFailure?
    private var history = (back: false, forward: false)
    /// The bundled reader's latest frame, shown whenever no live page is.
    private var local: ReaderSnapshot?
    /// Set only while a bundled address is handed over from a live page.
    private var leaving = false
    /// The reader's own steps, from half size to three times.
    private var tenths = 10

    init(_ page: ReaderPage) {
        self.page = page
        hub = .shared
    }

    // MARK: Input

    /// True when the live session handled this action alone.
    func takes(_ action: String, _ a: Double, _ b: Double) -> Bool {
        if action.hasPrefix("open:") { return open(String(action.dropFirst(5))) }
        if action.hasPrefix("retry:") { return retry(action) }
        switch action {
        case "stop":
            guard pending != nil || failure != nil else { return false }
            withdraw()
            return true
        case "home":
            withdraw()
            leaving = shown != nil
            return false
        case "resize":
            // Both keep up with the view. Either one can be shown next.
            if session != nil { run { try $0.resize(size.width, size.height) } }
            return false
        default:
            return shown != nil && command(action, a, b)
        }
    }

    private func open(_ text: String) -> Bool {
        guard let address = LiveAddress.remote(text) else {
            // Even a refused address replaces a pending load, as in the reader.
            withdraw()
            leaving = shown != nil
            return false
        }
        run { try $0.navigate(address) }
        return true
    }

    private func retry(_ action: String) -> Bool {
        guard let failure, failure.retry != 0, action == "retry:\(failure.retry)" else { return false }
        run { try $0.command(SessionRetry, failure.retry) }
        return true
    }

    private func command(_ action: String, _ a: Double, _ b: Double) -> Bool {
        guard let shown, let page else { return true }
        let scale = page.bounds.width / Double(size.width)
        switch action {
        case "back": run { try $0.command(SessionBack) }
        case "forward": run { try $0.command(SessionForward) }
        case "reload": run { try $0.command(SessionReload) }
        case "scroll":
            let offset = self.shown?.scroll(by: a / scale, view: Double(size.height)) ?? 0
            run { try $0.scroll(shown.document, offset) }
        case "click":
            guard let point = shown.hit(a / scale, b / scale + shown.scroll) else { break }
            run { try $0.activate(shown.document, point.operation, point.x, point.y) }
        case "zoom-in": zoom(tenths + 1)
        case "zoom-out": zoom(tenths - 1)
        case "zoom-reset": zoom(10)
        // The page has no focus of its own. Its keys must not reach the
        // bundled document, which is loaded but not visible.
        default: break
        }
        return true
    }

    private func zoom(_ value: Int) {
        tenths = min(30, max(5, value))
        run { try $0.resize(size.width, size.height) }
    }

    /// Page pixels, within what one frame can hold.
    private var size: (width: UInt16, height: UInt16) {
        let bounds = page?.bounds.size ?? .zero
        func axis(_ points: CGFloat) -> UInt16 {
            UInt16(min(2048, max(1, (points * 10 / CGFloat(tenths)).rounded(.up))))
        }
        return (axis(bounds.width), axis(bounds.height))
    }

    // MARK: Session

    private func run(_ event: (PageSession) throws -> [PageEffect]) {
        do {
            let session = try self.session ?? hub.session(width: size.width, height: size.height)
            self.session = session
            let effects = try event(session)
            var replaced = false
            for effect in effects { try carryOut(effect, for: session, &replaced) }
            publish(replaced: replaced)
        } catch {
            // A session that broke its contract cannot be asked to continue.
            close()
            failure = .lost
            publish(replaced: false)
        }
    }

    private func carryOut(_ effect: PageEffect, for session: PageSession, _ replaced: inout Bool) throws {
        let step = effect.record
        history = (step.can_go_back, step.can_go_forward)
        switch Int(step.kind) {
        case EffectOpen:
            settleBundled()
            pending = String(decoding: effect.text, as: UTF8.self)
            fallthrough
        case EffectFetch:
            hub.request(effect, tab: session.tab) { [weak self] receipt in
                self?.answer(session) { try $0.broker(receipt) }
            }
        case EffectScan, EffectRaster:
            hub.render(effect, tab: session.tab) { [weak self] result in
                self?.answer(session) { try $0.render(step, result) }
            }
        case EffectCommit:
            guard let next = LivePage(effect) else { throw PageFailure.output }
            (shown, pending, failure, replaced) = (next, nil, nil, true)
            drawn += 1
        case EffectShow:
            guard shown?.show(effect) == true else { throw PageFailure.output }
            drawn += 1
        case EffectDiscard: shown?.discard(step.operation)
        case EffectMove:
            settleBundled()
            shown?.move(effect)
        case EffectCancel: hub.cancel(step.document)
        case EffectFail:
            failure = LiveFailure(effect)
            // A band of the visible page can fail beside a pending load.
            if step.document != shown?.document { pending = nil }
        case EffectOmit: break
        default: throw PageFailure.output
        }
    }

    /// INVARIANT: Only the session that asked may take an answer. It then
    /// refuses one for retired work itself.
    private func answer(_ asked: PageSession, _ event: (PageSession) throws -> [PageEffect]) {
        if session === asked { run(event) }
    }

    /// The two halves never load at once, so only one address is pending
    /// and an old refusal cannot stand beside a new load.
    private func settleBundled() {
        failure = nil
        if local?.pending != nil || local?.error != nil { page?.stopBundled() }
    }

    /// The bundled reader stopped on this session's behalf. Do not show it.
    func settled(_ frame: ReaderSnapshot) { local = frame }

    /// Drop a pending or failed load and keep the visible page.
    private func withdraw() {
        guard pending != nil || failure != nil else { return }
        // A stop reports nothing back, so clear both here.
        (pending, failure) = (nil, nil)
        run { try $0.command(SessionStop) }
    }

    /// Release everything. Used when the tab closes or leaves for a bundled
    /// page. A closed session is never used again.
    func close() {
        let effects = (try? session?.command(SessionClose)) ?? []
        for effect in effects where effect.record.kind == EffectCancel { hub.cancel(effect.record.document) }
        (session, shown, pending, failure, history) = (nil, nil, nil, nil, (false, false))
    }

    // MARK: Output

    /// A picture of the live page from the frames it holds, or nil for a
    /// bundled page. It asks the session for nothing.
    func sketch(top: CGFloat) -> Sketch? {
        shown.map { Sketch(bands: $0.pictures, page: NSSize(width: CGFloat(size.width), height: $0.height), top: top) }
    }

    private func publish(replaced: Bool) {
        if let frame = visible(replaced: replaced) { page?.install(frame) }
    }

    private func visible(replaced: Bool) -> ReaderSnapshot? {
        guard let shown else { return local?.overlaid(pending: pending, failure: failure) }
        let bundled = local
        return ReaderSnapshot(
            generation: bundled?.generation ?? 0, replacedDocument: replaced, url: shown.address,
            title: shown.title, canBack: history.back, canForward: history.forward, scroll: shown.scroll,
            zoom: Double(page?.bounds.width ?? 0) / Double(size.width), focus: nil,
            error: failure?.message ?? bundled?.error, pending: pending ?? bundled?.pending,
            failedAddress: failure == nil ? bundled?.failedAddress : failure?.destination,
            retry: failure?.retry ?? bundled?.retry ?? 0,
            scene: .init(height: shown.height, links: [], items: [], runs: []))
    }

    /// Every frame of the bundled reader passes here before it is shown.
    func compose(_ frame: ReaderSnapshot) -> ReaderSnapshot {
        let before = local
        local = frame
        let crossed = leaving && frame.pending == nil && frame.error == nil
        leaving = false
        if shown != nil {
            // Keep the old page until the bundled one is ready to replace it.
            guard frame.replacedDocument || crossed else { return visible(replaced: false) ?? frame }
            close()
            return frame.overlaid(pending: nil, failure: nil, replaced: true)
        }
        // A link or Back in the bundled page is a newer intent.
        if pending != nil || failure != nil,
           frame.pending != nil || frame.error != nil || frame.replacedDocument || frame.url != before?.url {
            close()
        }
        return frame.overlaid(pending: pending, failure: failure)
    }

    /// False leaves the drawing to the bundled reader.
    func draw(_ frame: ReaderSnapshot, in bounds: NSRect, backing: CGFloat) -> Bool {
        guard let shown else { return false }
        shown.draw(in: bounds, backing: backing)
        frame.drawThumb(in: bounds)
        return true
    }
}

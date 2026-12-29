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
            if session != nil { resize() }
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
        let scale = page.bounds.width / Double(shown.view.width)
        switch action {
        case "back": run { try $0.command(SessionBack) }
        case "forward": run { try $0.command(SessionForward) }
        case "reload": run { try $0.command(SessionReload) }
        case "scroll":
            let offset = self.shown?.scroll(by: a / scale) ?? 0
            let across = self.shown?.horizontal(b / scale) ?? 0
            run { try $0.scroll(shown.document, offset, across: across) }
        case "click":
            guard let point = shown.hit(a / scale, b / scale) else { break }
            #if HTTPS_BROWSER || LIVE_PATH_CHECKS
            if let window = page.window, let session, let field = session.field(shown.document, point) {
                let editor = LiveSearch(origin: field.origin, width: window.frame.width)
                editor.present(on: window) { [weak self, weak session, weak page, weak window] text in
                    guard let self, let session, let window, self.session === session,
                          page?.window === window, self.shown?.document == field.document else { return }
                    self.run { try $0.submit(field, text) }
                }
                break
            }
            #endif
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
        resize()
    }

    private var view: LiveView {
        LiveView(page?.bounds.size ?? .zero, zoom: tenths, backing: page?.window?.backingScaleFactor ?? 1)
    }

    /// Follow the window, its display and the zoom.
    private func resize() {
        let view = view
        shown?.resize(view)
        run { try $0.view(view.width, view.height, view.tenths) }
    }

    // MARK: Session

    private func run(_ event: (PageSession) throws -> [PageEffect]) {
        do {
            let session = try self.session ?? hub.session(view)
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
            // The broker needs the full query, the loading notice only its path.
            pending = String(decoding: effect.text.prefix { $0 != UInt8(ascii: "?") }, as: UTF8.self)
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
            guard let next = LivePage(effect, in: view) else { throw PageFailure.output }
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

    private func publish(replaced: Bool) {
        if let frame = visible(replaced: replaced) { page?.install(frame) }
    }

    private func visible(replaced: Bool) -> ReaderSnapshot? {
        guard let shown else { return local?.overlaid(pending: pending, failure: failure) }
        return .remote(shown, local, history, Double(page?.bounds.width ?? 0), pending, failure, replaced)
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

import AppKit

// The test supplies the key window because ordering real windows would
// disturb desktop focus. Tab changes still go through ReaderWindow.
final class ReaderApp: NSApplication {
    private(set) weak var foreground: ActionHost?
    // The visible run asks AppKit which window is key instead of supplying it.
    static let visible = CommandLine.arguments.contains("--visible")
    override var keyWindow: NSWindow? {
        Self.visible ? super.keyWindow : foreground?.reader.window
    }
    private lazy var blank = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 240, height: 80),
                                      styleMask: [.titled], backing: .buffered, defer: false)

    func focus(_ host: ActionHost?) {
        guard host !== foreground else { return }
        foreground?.flow.interrupt("blur")
        foreground = host
        if Self.visible { present(host?.reader.window ?? blank) }
        host?.activate()
    }

    private func present(_ window: NSWindow) {
        DesktopGuard.check()
        window.isReleasedWhenClosed = false
        activate()
        window.makeKeyAndOrderFront(nil)
        // The fixture owns this call stack, so handle window events here
        // until the real focus change arrives. Fail rather than simulate it.
        let deadline = Date().addingTimeInterval(2)
        while super.keyWindow !== window || !window.occlusionState.contains(.visible) {
            precondition(Date() < deadline, "Window did not take visible focus")
            if let event = nextEvent(matching: .any, until: Date().addingTimeInterval(0.01),
                                     inMode: .default, dequeue: true) { sendEvent(event) }
        }
    }

    override func sendAction(_ action: Selector, to target: Any?, from sender: Any?) -> Bool {
        let delivered = super.sendAction(action, to: target, from: sender)
        foreground?.observeSelection()
        return delivered
    }

    // Required by ReaderMenu's selectors. No menu or launch delegate runs.
    @objc func newWindow() { preconditionFailure() }
    @objc func newPrivateWindow() { preconditionFailure() }
}

@MainActor
final class ActionHost {
    let reader: ReaderWindow
    let flow: Workflow
    private weak var selected: ReaderTab?
    private var original: ((ReaderSnapshot) -> Void)?
    private var committed: String?
    private var pending = false

    init(_ session: ActionSession, privateMode: Bool = false) {
        reader = ReaderWindow(privateMode: privateMode)
        flow = Workflow(session, reader: reader)
        flow.view.acceptsInput = { [weak self] in
            guard let self, NSApp.keyWindow === reader.window,
                  reader.tabCount > 0, selected === reader.currentTab,
                  flow.view.window === reader.window,
                  let snapshot = try? reader.page.snapshot() else { return false }
            return !pending && snapshot.pending == nil && snapshot.url == committed
        }
        reader.onClose = { [weak self] in
            guard let self else { return }
            let app = NSApp as! ReaderApp
            if app.foreground === self { app.focus(nil) }
            flow.interrupt("close")
            selected = nil
            original = nil
        }
    }

    func activate() {
        precondition(reader.window.isVisible == ReaderApp.visible && reader.library == nil && reader.tabCount > 0)
        if selected === reader.currentTab { showRequests() }
        else { observeSelection() }
        flow.select()
    }

    func observeSelection() {
        guard reader.tabCount > 0, selected !== reader.currentTab else { return }
        // Bind a fresh action identity even when a retained ReaderPage is
        // reopened. Only the selected tab represents this window in Rust.
        selected?.page.onPresent = original
        let tab = reader.currentTab
        selected = tab
        original = tab.page.onPresent
        tab.page.onPresent = { [weak self, weak tab, original] frame in
            original?(frame)
            guard let self, let tab, selected === tab else { return }
            observe(frame)
        }
        bind(try! tab.page.snapshot())
    }

    private func observe(_ frame: ReaderSnapshot) {
        if frame.pending != nil || frame.error != nil {
            // Discard intent at navigation start, even if preparation later
            // fails or is stopped and the old address remains committed.
            pending = frame.pending != nil
            flow.interrupt("stop")
        } else if pending || frame.replacedDocument || committed != frame.url {
            bind(frame)
        }
    }

    private func bind(_ frame: ReaderSnapshot) {
        let tag: String
        switch frame.url {
        case "fixture://reader/index.html": tag = "home"
        case "fixture://reader/index.html#top": tag = "top"
        case "fixture://reader/guide.html": tag = "guide"
        case "fixture://reader/color.html": tag = "color"
        default: preconditionFailure("Unexpected fixture commit")
        }
        let bound = flow.check(tag, "OK")
        precondition(text(bound.detail) == frame.url)
        committed = frame.url
        pending = frame.pending != nil
        showRequests()
    }

    func showRequests() {
        let panel = flow.view
        guard !pending, NSApp.keyWindow === reader.window else {
            panel.isHidden = true
            return
        }
        panel.origin.stringValue = "Fixture actions"
        panel.mode.stringValue = reader.privateMode ? "Private window" : "Normal window"
        panel.display("Choose a simulation", "All samples stay in memory.",
                      [("Handoff", "viewer"), ("Share", "upload"), ("Save", "download")]) {
            [weak self] event in self?.flow.request(event)
        }
        panel.isHidden = false
        reader.window.contentView?.layoutSubtreeIfNeeded()
    }
}

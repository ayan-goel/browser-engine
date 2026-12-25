import AppKit

/// Measurements appear on request, stay beside the page and tell the truth.
@MainActor
enum RulerChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        guard !Rulers.shown else { throw Failure("Rulers were on before anyone asked") }
        defer { Rulers.shown = false }
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        let host = ReaderWindow(library: records.store)
        let start = ReaderWindow(start: true)
        defer { host.window.close(); start.window.close() }
        for window in [host, start] {
            window.window.setContentSize(NSSize(width: 1052, height: 781))
            window.window.contentView?.layoutSubtreeIfNeeded()
        }
        let plain = host.page.bounds.size
        let item = NSMenuItem(title: "", action: #selector(host.toggleRulers), keyEquivalent: "r")
        guard host.rulers.isHidden, host.validateMenuItem(item), item.title == "Show Rulers" else {
            throw Failure("Rulers are not offered")
        }
        guard let app = NSApp as? ShellTestApplication else { throw Failure("Missing test application") }
        app.testWindow = host.window
        defer { app.testWindow = nil }
        guard let event = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [.command, .option], timestamp: 0,
                                           windowNumber: host.window.windowNumber, context: nil, characters: "r",
                                           charactersIgnoringModifiers: "r", isARepeat: false, keyCode: 15),
              NSApp.mainMenu?.performKeyEquivalent(with: event) == true else { throw Failure("Rulers shortcut failed") }
        guard Rulers.shown, !host.rulers.isHidden, start.rulers.isHidden,
              host.page.bounds.width == plain.width - Rulers.side, host.page.bounds.height == plain.height - Rulers.top else {
            throw Failure("Rulers did not take their own space")
        }
        _ = host.validateMenuItem(item)
        guard item.title == "Hide Rulers" else { throw Failure("Rulers command has the wrong name") }
        host.page.send("next")
        let frame = try host.page.snapshot()
        let runs = frame.scene.runs.filter { $0.link == 0 }
        guard let column = host.rulers.column, let left = frame.scene.runs.map(\.x).min(), column.lowerBound == left,
              let measured = host.rulers.measured, let line = runs.first, abs(measured.width - line.width) < 0.01,
              host.toolbar.destination.stringValue == "Opens guide.html", frame.scene.links[0] == "./guide.html",
              host.location.stringValue == frame.url else { throw Failure("Rulers do not match the layout") }
        try await ChromeCapture.pictures(host)
        for dark in [false, true] { try ChromeCapture.save(host, "rulers", width: 1052, height: 781, dark: dark) }
        guard let root = host.window.contentView else { throw Failure("Missing content view") }
        let page = host.page.convert(host.page.bounds, to: root)
        for edge in [NSRect(x: 0, y: 0, width: 900, height: Rulers.top), NSRect(x: 0, y: 0, width: Rulers.side, height: 700)] {
            guard !host.rulers.convert(edge, to: root).insetBy(dx: 1, dy: 1).intersects(page) else {
                throw Failure("A measurement covers the page")
            }
        }
        host.toggleRulers()
        host.window.contentView?.layoutSubtreeIfNeeded()
        guard host.rulers.isHidden, host.page.bounds.size == plain else { throw Failure("Hidden rulers kept their space") }
        print("Ruler checks passed.")
    }
}

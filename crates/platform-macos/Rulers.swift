import AppKit

/// Measurements from the engine's own layout, beside the page and never over
/// it. They stay hidden until the person asks for them in the View menu.
final class Rulers: NSView {
    static let top: CGFloat = 16
    static let side: CGFloat = 52
    static let changed = Notification.Name("RulersChanged")
    /// One choice for every open window. It ends with the app, so nothing new
    /// is written to disk for it.
    static var shown = false {
        didSet { if shown != oldValue { NotificationCenter.default.post(name: changed, object: nil) } }
    }

    private var frameShown: ReaderSnapshot?
    private var width: CGFloat = 0
    private let ground: NSColor
    override var isFlipped: Bool { true }

    init(privateMode: Bool) {
        ground = privateMode ? Tone.privateBar : Tone.bar
        super.init(frame: .zero)
        isHidden = true
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("Rulers")
    }

    required init?(coder: NSCoder) { nil }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    func show(_ frame: ReaderSnapshot, width: CGFloat) {
        frameShown = frame
        self.width = width
        setAccessibilityValue(summary)
        needsDisplay = true
    }

    /// The text column in CSS pixels, from its first letter to its last.
    var column: ClosedRange<CGFloat>? {
        guard let runs = frameShown?.scene.runs.filter({ !$0.text.isEmpty && $0.width > 0 }),
              let left = runs.map(\.x).min(), let right = runs.map({ $0.x + $0.width }).max() else { return nil }
        return left...right
    }

    /// The width of the focused link's first line, the only number shown
    /// beside the page. A number on every line would compete with the text.
    var measured: (row: CGFloat, width: CGFloat)? {
        guard let frame = frameShown, let focus = frame.focus,
              let run = frame.scene.runs.first(where: { $0.link == focus }) else { return nil }
        let line = frame.scene.runs.filter { $0.link == focus && $0.y == run.y }
        return (run.y + run.height / 2, line.map(\.width).reduce(0, +))
    }

    var summary: String {
        guard let frame = frameShown, let column else { return "" }
        let text = "Page \(Int(width / frame.zoom)) pixels wide, text column \(Int(column.upperBound - column.lowerBound))"
        return measured.map { text + ", focused line \(Int($0.width.rounded()))" } ?? text
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let frame = frameShown else { return }
        let across = NSRect(x: 0, y: 0, width: bounds.width, height: Self.top)
        ground.setFill()
        across.fill()
        NSRect(x: 0, y: 0, width: Self.side, height: bounds.height).fill()
        Tone.line.setFill()
        NSRect(x: 0, y: Self.top - 1, width: bounds.width, height: 1).fill()
        NSRect(x: Self.side - 1, y: Self.top, width: 1, height: bounds.height).fill()
        var mark = 0
        while CGFloat(mark) * frame.zoom < width {
            let x = Self.side + CGFloat(mark) * frame.zoom
            let long = mark % 200 == 0
            Tone.line.setFill()
            NSRect(x: x, y: long ? 0 : 10, width: 1, height: long ? 16 : 6).fill()
            if long { "\(mark)".draw(in: NSRect(x: x + 3, y: -1, width: 44, height: 14), Face.text(10), Tone.detail) }
            mark += 100
        }
        if let column {
            Tone.signal.setFill()
            NSRect(x: Self.side + column.lowerBound * frame.zoom, y: Self.top - 3,
                   width: (column.upperBound - column.lowerBound) * frame.zoom, height: 3).fill()
        }
        drawLines(frame)
    }

    private func drawLines(_ frame: ReaderSnapshot) {
        NSGraphicsContext.saveGraphicsState()
        NSRect(x: 0, y: Self.top, width: Self.side, height: bounds.height - Self.top).clip()
        let hot = measured
        var last = -CGFloat.infinity
        for run in frame.scene.runs {
            let center = run.y + run.height / 2
            let y = Self.top + (center - frame.scroll) * frame.zoom
            guard y >= Self.top, y <= bounds.height, abs(center - last) > 4 else { continue }
            last = center
            let chosen = hot.map { abs($0.row - center) < 1 } ?? false
            (chosen ? Tone.signal : Tone.line).setFill()
            NSRect(x: Self.side - 6, y: y.rounded(), width: 5, height: 1).fill()
            if chosen, let hot {
                "\(Int(hot.width.rounded())) px".draw(in: NSRect(x: 0, y: y - 7, width: Self.side - 8, height: 14),
                                                      Face.text(10), Tone.signal, .right)
            }
        }
        NSGraphicsContext.restoreGraphicsState()
    }
}

extension ReaderWindow {
    @objc func toggleRulers() { Rulers.shown.toggle() }

    @objc func rulersChanged() {
        adaptChrome()
        window.contentView?.layoutSubtreeIfNeeded()
        if tabCount > 0, let frame = try? page.snapshot() { rulers.show(frame, width: page.bounds.width) }
    }
}

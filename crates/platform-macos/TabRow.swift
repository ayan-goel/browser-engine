import AppKit

/// One tab in the column. It is the page itself in miniature while there is
/// room, and two lines of text in a full target when there is not.
final class TabRow: RowButton {
    enum Form: Equatable { case picture(CGFloat), title }
    static let sheetTop: CGFloat = 8

    var address = "" { didSet { needsDisplay = true } }
    var start = false { didSet { needsDisplay = true } }
    var waiting = false { didSet { needsDisplay = true } }
    var form = Form.title { didSet { if form != oldValue { needsDisplay = true } } }
    var sketch: Sketch? { didSet { needsDisplay = true } }
    /// The picture still shows the page that this tab just left.
    var stale = false { didSet { if stale != oldValue { needsDisplay = true } } }
    /// The visible part of the page and any find results, in CSS rows.
    var view: ClosedRange<CGFloat>? { didSet { if view != oldValue { needsDisplay = true } } }
    var marks: [CGFloat] = [] { didSet { if marks != oldValue { needsDisplay = true } } }
    /// The first CSS row in the column. Only a long page starts below its top.
    var first: CGFloat = 0 { didSet { if first != oldValue { needsDisplay = true } } }
    /// Moves the page while the pointer drags its place in the miniature.
    var move: (CGFloat) -> Void = { _ in }
    /// Tells tabs with the same title apart. It repeats the committed address.
    var detail: String? {
        didSet {
            needsDisplay = true
            setAccessibilityHelp(detail)
            cell?.setAccessibilityHelp(detail)
        }
    }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setButtonType(.pushOnPushOff)
        cell?.setAccessibilityRole(.radioButton)
        cell?.setAccessibilitySubrole(.tabButtonSubrole)
    }

    required init?(coder: NSCoder) { nil }
    override var rounding: CGFloat { 0 }

    var pageKey: String {
        address.split(separator: "/", omittingEmptySubsequences: true).last.map(String.init) ?? address
    }

    // MARK: Size

    /// Height of the whole page at the column's scale. A new tab is a blank
    /// sheet. Zero means that no picture may be shown.
    var whole: CGFloat {
        if start { return 64 }
        guard let sketch, sketch.image != nil else { return 0 }
        return min(Miniatures.tallest, max(28, sketch.page.height * scale))
    }

    private var scale: CGFloat { sketch.map { Miniatures.width / $0.page.width } ?? 0 }
    private var chosen: Bool { state == .on }
    /// The selected row leaves space for its close control.
    private var textWidth: CGFloat { chosen ? 88 : 120 }

    private var titleLines: Int {
        detail == nil ? title.lines(Face.text(11, bold: chosen), width: textWidth, limit: 2) : 1
    }

    /// A selected row always has two lines of room, so its close control
    /// keeps a 44 pt target beside the title.
    func height(sheet: CGFloat) -> CGFloat {
        let lines = titleLines + (detail == nil ? 0 : 1)
        return Self.sheetTop + sheet + 5 + 14 * CGFloat(chosen ? 2 : lines) + 9
    }

    // MARK: Drawing

    private func sheet(_ height: CGFloat) -> NSRect {
        NSRect(x: 16, y: Self.sheetTop, width: Miniatures.width, height: height)
    }

    override func draw(_ dirtyRect: NSRect) {
        let hidden = (window?.delegate as? ReaderWindow)?.privateMode == true
        if chosen { (hidden ? Tone.privateBar : Tone.bar).setFill(); bounds.fill() }
        else if hovered || isHighlighted { Tone.hover.withAlphaComponent(0.6).setFill(); bounds.fill() }
        let ink = chosen ? Tone.text : Tone.railDetail
        let font = Face.text(11, bold: chosen)
        guard case .picture(let height) = form else {
            let lines = titleLines + (detail == nil ? 0 : 1)
            let top = floor((bounds.height - 14 * CGFloat(lines)) / 2)
            caption(at: top, ink, font)
            return
        }
        let box = sheet(height)
        if start {
            Tone.text.setStroke()
            NSBezierPath(rect: box.insetBy(dx: 0.5, dy: 0.5)).stroke()
        } else {
            NSColor.white.setFill()
            box.fill()
            // Fade a page from the moment it is being replaced until the
            // picture of the next one is ready.
            sketch?.draw(from: first, in: box, alpha: waiting || stale ? 0.35 : 1)
        }
        if chosen, !start { place(in: box) }
        caption(at: box.maxY + 5, ink, font)
    }

    private func caption(at top: CGFloat, _ ink: NSColor, _ font: NSFont) {
        let lines = CGFloat(titleLines)
        title.fill(NSRect(x: 16, y: top, width: textWidth, height: 14 * lines), font, ink, line: 14)
        detail?.fill(NSRect(x: 16, y: top + 14 * lines, width: textWidth, height: 14), Face.text(11), Tone.detail, line: 14)
    }

    /// Frame the part of the page on screen, and mark each find result.
    private func place(in box: NSRect) {
        Tone.signal.setFill()
        for row in marks {
            let y = box.minY + (row - first) * scale
            if box.minY...box.maxY ~= y { NSRect(x: box.maxX + 6, y: y - 1, width: 6, height: 2).fill() }
        }
        guard let view else { return }
        let top = max(box.minY, box.minY + (view.lowerBound - first) * scale)
        let end = min(box.maxY, box.minY + (view.upperBound - first) * scale)
        guard end > top else { return }
        let frame = NSBezierPath(rect: NSRect(x: box.minX - 2, y: top - 2, width: box.width + 4, height: end - top + 4))
        frame.lineWidth = 2
        Tone.signal.setStroke()
        frame.stroke()
    }

    // MARK: Pointer

    /// The pointer moves the page only from the selected tab's own picture.
    /// Everywhere else a press selects the tab, as any button would.
    override func mouseDown(with event: NSEvent) {
        guard drag(event) else { super.mouseDown(with: event); return }
        while let next = window?.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]), next.type == .leftMouseDragged {
            _ = drag(next, inside: false)
        }
    }

    private func drag(_ event: NSEvent, inside: Bool = true) -> Bool {
        guard chosen, !start, scale > 0, let view, case .picture(let height) = form else { return false }
        let box = sheet(height)
        let point = convert(event.locationInWindow, from: nil)
        guard !inside || box.contains(point) else { return false }
        let row = first + (min(max(point.y, box.minY), box.maxY) - box.minY) / scale
        move(row - (view.upperBound - view.lowerBound) / 2)
        return true
    }
}

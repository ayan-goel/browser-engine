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
        // Whole points keep every tab's edge sharp and exactly in view.
        return min(Miniatures.tallest, max(28, (sketch.page.height * scale).rounded()))
    }

    private var scale: CGFloat { sketch.map { Miniatures.width / $0.page.width } ?? 0 }
    private var chosen: Bool { state == .on }
    /// The selected row leaves space for its close control.
    private var textWidth: CGFloat { chosen ? 88 : 120 }

    /// Selecting a tab narrows its title for the close control. It may then
    /// take a third line, so that being selected never cuts a title short.
    private var titleLines: Int { title.lines(Face.text(11, bold: chosen), width: textWidth, limit: chosen ? 3 : 2) }
    private var textHeight: CGFloat { 14 * CGFloat(titleLines + (detail == nil ? 0 : 1)) }

    /// The same space follows every tab, whatever its form.
    func height(sheet: CGFloat) -> CGFloat { Self.sheetTop + sheet + 5 + textHeight + 9 }
    var titleHeight: CGFloat { max(44, textHeight + 16) }

    private var captionTop: CGFloat {
        if case .picture(let height) = form { return Self.sheetTop + height + 5 }
        return floor((bounds.height - textHeight) / 2)
    }

    /// The close control's target in this row, and its symbol's place on the
    /// first line of the title.
    var closing: (frame: NSRect, center: CGFloat) {
        let top = bounds.height - 44
        return (NSRect(x: bounds.width - 44, y: top, width: 44, height: 44), captionTop + 7 - top)
    }

    /// The first CSS row in a sheet of this height. A short window can crop
    /// the selected page further, and its place must stay in the picture.
    private func start(_ height: CGFloat) -> CGFloat {
        guard chosen, let view, let sketch, scale > 0 else { return first }
        let reach = height / scale
        guard sketch.page.height > reach + 1 else { return 0 }
        return min(max(0, view.lowerBound - reach / 4), sketch.page.height - reach)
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
            caption(at: captionTop, ink, font)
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
            sketch?.draw(from: start(height), in: box, alpha: waiting || stale ? 0.35 : 1)
        }
        if chosen, !start { place(in: box) }
        caption(at: captionTop, ink, font)
    }

    private func caption(at top: CGFloat, _ ink: NSColor, _ font: NSFont) {
        let lines = CGFloat(titleLines)
        title.fill(NSRect(x: 16, y: top, width: textWidth, height: 14 * lines), font, ink, line: 14)
        detail?.fill(NSRect(x: 16, y: top + 14 * lines, width: textWidth, height: 14), Face.text(11), Tone.detail, line: 14)
    }

    /// Frame the part of the page on screen, and mark each find result.
    private func place(in box: NSRect) {
        let origin = start(box.height)
        Tone.signal.setFill()
        for row in marks {
            let y = box.minY + (row - origin) * scale
            if box.minY...box.maxY ~= y { NSRect(x: box.maxX + 6, y: y - 1, width: 6, height: 2).fill() }
        }
        guard let view else { return }
        let top = max(box.minY, box.minY + (view.lowerBound - origin) * scale)
        let end = min(box.maxY, box.minY + (view.upperBound - origin) * scale)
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
        let row = start(height) + (min(max(point.y, box.minY), box.maxY) - box.minY) / scale
        move(row - (view.upperBound - view.lowerBound) / 2)
        return true
    }
}

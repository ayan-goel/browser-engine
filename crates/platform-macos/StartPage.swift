import AppKit

/// One bundled page at full length. The picture is the control, and the
/// paragraph under the pointer is the place it opens.
final class GalleyButton: RowButton {
    let page: BundledPage
    fileprivate(set) var sketch: Sketch? { didSet { needsDisplay = true } }
    /// How far the page was read, in thousandths, if history has it.
    var read: Int? {
        didSet {
            needsDisplay = true
            cell?.setAccessibilityHelp(caption)
        }
    }
    fileprivate var picked: CGFloat?
    fileprivate var titleLines: CGFloat = 1
    override var rounding: CGFloat { 0 }

    init(_ page: BundledPage, _ target: StartPage) {
        self.page = page
        super.init(page.title, target, #selector(StartPage.choose(_:)))
        describe(page.title)
        cell?.setAccessibilityHelp(caption)
        clipsToBounds = true
    }

    required init?(coder: NSCoder) { nil }

    static func describe(_ read: Int) -> String { read >= 995 ? "Read to the end" : "\((read + 5) / 10)% read" }
    var caption: String { read.map(Self.describe) ?? page.key }

    var sheet: NSRect {
        let top = 12 + 16 * titleLines + 24
        let length = sketch.map { $0.page.height * bounds.width / $0.page.width } ?? 0
        return NSRect(x: 0, y: top, width: bounds.width, height: max(0, min(bounds.height - top, length)))
    }

    /// The CSS row of the picture under a point, if it is on the page.
    private func row(at point: NSPoint) -> CGFloat? {
        guard let sketch, sheet.contains(point) else { return nil }
        return (point.y - sheet.minY) * sketch.page.width / bounds.width
    }

    /// Visible characters above the picked paragraph. The keyboard opens the top.
    var characters: Int {
        guard let sketch, let picked else { return 0 }
        return Int(sketch.place(picked).characters)
    }

    override func mouseDown(with event: NSEvent) {
        picked = row(at: convert(event.locationInWindow, from: nil))
        super.mouseDown(with: event)
        picked = nil
    }

    override func keyDown(with event: NSEvent) {
        // The pages stand side by side, so either pair of arrows moves along.
        guard [123, 124].contains(event.keyCode), let owner = target as? StartPage else { super.keyDown(with: event); return }
        owner.step(from: self, by: event.keyCode == 124 ? 1 : -1)
    }

    override var plate: NSRect { sheet.isEmpty ? bounds : sheet }

    override func draw(_ dirtyRect: NSRect) {
        let ink = isEnabled ? Tone.text : Tone.detail
        title.fill(NSRect(x: 0, y: 12, width: bounds.width, height: 16 * titleLines), Face.text(bold: true), ink, line: 16)
        caption.draw(in: NSRect(x: 0, y: 12 + 16 * titleLines, width: bounds.width, height: 16), Face.text(11), Tone.detail)
        guard let sketch, !sheet.isEmpty else { return }
        NSColor.white.setFill()
        sheet.fill()
        sketch.draw(from: 0, in: sheet, alpha: isEnabled ? 1 : 0.35)
        if isEnabled && (hovered || isHighlighted) {
            Tone.text.setStroke()
            let edge = NSBezierPath(rect: sheet.insetBy(dx: 1, dy: 1))
            edge.lineWidth = 2
            edge.stroke()
        }
        guard let read, read < 995 else { return }
        // The mark sits between two lines of text, never through one.
        let place = sketch.place(CGFloat(read) / 1000 * sketch.page.height)
        let y = sheet.minY + place.row * bounds.width / sketch.page.width
        Tone.signal.setFill()
        if y < sheet.maxY { NSRect(x: 0, y: y - 1, width: bounds.width, height: 2).fill() }
    }
}

/// The new tab page. It covers its own tab's page until that tab commits, so
/// closing or switching never loses a separate loading reader.
final class StartPage: Plate {
    /// The width at which the engine lays these pages out for the pictures.
    static let layout: CGFloat = 600
    private weak var owner: ReaderWindow?
    private(set) var rows: [GalleyButton] = []
    private var painted: CGFloat = 0

    init(owner: ReaderWindow) {
        self.owner = owner
        super.init(frame: .zero)
        fill = owner.privateMode ? Tone.privateBar : Tone.bar
        rows = BundledPage.allCases.map { GalleyButton($0, self) }
        rows.forEach(addSubview)
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("New Tab")
    }

    required init?(coder: NSCoder) { nil }
    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        switch event.keyCode {
        case 53: owner?.stopPage()
        case 124, 125: window?.makeFirstResponder(rows.first)
        case 123, 126: window?.makeFirstResponder(rows.last)
        default: super.keyDown(with: event)
        }
    }

    override func cancelOperation(_ sender: Any?) { owner?.stopPage() }

    func step(from row: GalleyButton, by offset: Int) {
        guard let index = rows.firstIndex(of: row), rows.indices.contains(index + offset) else { return }
        window?.makeFirstResponder(rows[index + offset])
    }

    /// Pages rest while their own tab loads. Stop or a failure returns them.
    func show(loading: Bool) {
        for row in rows where row.isEnabled == loading { row.isEnabled = !loading }
    }

    /// Take positions from the records in memory. A private window has none.
    func recall() {
        let positions = owner?.library?.state?.positions ?? [:]
        for row in rows where row.read != positions[row.page.url] { row.read = positions[row.page.url] }
    }

    @objc func choose(_ row: GalleyButton) {
        // A retained row can fire after its tab left the start page.
        guard window != nil, rows.contains(where: { $0 === row }), let owner,
              owner.tabCount > 0, owner.currentTab.showsStart else { return }
        owner.window.makeFirstResponder(self)
        owner.currentTab.destination = (row.page.url, row.characters)
        owner.openFromStart(row.page.url)
    }

    // MARK: Pictures

    /// The pictures exist only while a new tab is on screen.
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard window == nil else { recall(); return }
        painted = 0
        for row in rows { row.sketch = nil }
    }

    private func paint(_ width: CGFloat) {
        // A small change reuses the picture. Live resizing would otherwise
        // queue a full set for every point the window moves.
        guard window != nil, width >= 40, painted == 0 || abs(width - painted) > 24 else { return }
        painted = width
        for row in rows {
            let sketch = Sketch.bundled(row.page, layout: Self.layout, width: min(600, Int(width) * 2), height: 1700)
            sketch?.paint { [weak self, weak row] sketch in
                guard let self, window != nil, painted == width, sketch.image != nil else { return }
                row?.sketch = sketch
                needsLayout = true
            }
        }
    }

    override func layout() {
        super.layout()
        let small = bounds.width < 700
        let (margin, gap): (CGFloat, CGFloat) = small ? (16, 12) : (24, 20)
        let width = floor(min(360, (bounds.width - 2 * margin - 2 * gap) / 3))
        // Titles share one height, so the pages hang from one line.
        let lines = rows.map { $0.title.lines(Face.text(bold: true), width: width, limit: 2) }.max() ?? 1
        for (index, row) in rows.enumerated() {
            row.titleLines = CGFloat(lines)
            row.frame = NSRect(x: margin + CGFloat(index) * (width + gap), y: 0, width: max(0, width), height: bounds.height)
            row.needsDisplay = true
        }
        paint(width)
    }
}

extension ReaderWindow {
    /// Keep the overlay in step with the selected tab. Its page stays hidden
    /// so neither keys nor an assistive client can reach a covered link.
    func showStart(_ frame: ReaderSnapshot?) {
        let visible = currentTab.showsStart
        if visible, start.superview == nil {
            start.frame = page.superview?.bounds ?? .zero
            start.autoresizingMask = [.width, .height]
            page.superview?.addSubview(start)
        } else if !visible, start.superview != nil {
            let focused = window.firstResponder as? NSView
            // Leave a draft alone. Otherwise reading starts at the new page.
            let hand = focused?.isDescendant(of: start) == true
                || (location.currentEditor() != nil && currentTab.draft == nil)
            start.removeFromSuperview()
            page.isHidden = false
            if hand { window.makeFirstResponder(page) }
        }
        page.isHidden = visible
        start.show(loading: visible && frame?.pending != nil)
    }

    func openFromStart(_ address: String) {
        page.open(address)
        // The home document is already committed under this page, so opening
        // it again is a move within one document and delivers no replacement.
        if let frame = try? page.snapshot(), frame.pending == nil, frame.error == nil { leaveStart() }
    }

    func leaveStart() {
        guard currentTab.showsStart, let frame = try? page.snapshot() else { return }
        currentTab.showsStart = false
        updateTabs()
        adaptChrome()
        present(frame)
        currentTab.resume()
        currentTab.arrive()
    }
}

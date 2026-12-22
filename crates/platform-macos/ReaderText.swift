import AppKit

final class ReaderText: NSView {
    private(set) weak var page: ReaderPage?
    private(set) var address: String?
    private var scale: CGFloat?
    private var width: CGFloat?
    private var map: TextMap?
    private var anchor: Int?
    private var dragged = false
    private(set) var selection: NSRange? { didSet { needsDisplay = true } }
    var selectedText: String? {
        guard let selection else { return nil }
        return map?.content.substring(with: selection)
    }

    override var isFlipped: Bool { true }

    func attach(to page: ReaderPage) {
        self.page = page
        frame = page.bounds
        autoresizingMask = [.width, .height]
        clipsToBounds = true
        page.addSubview(self)
    }

    func detach() {
        page?.setAccessibilityChildren([])
        removeFromSuperview()
        page = nil
        map = nil
        address = nil
        clear()
    }

    func invalidateDocument() {
        clear()
        address = nil
        page?.setAccessibilityChildren([])
    }

    func clear() {
        selection = nil
        anchor = nil
    }

    func present(_ snapshot: ReaderSnapshot) {
        guard let page else { return }
        needsDisplay = true
        // Prefix measurements are scoped to one frame. Refresh the run
        // references on scroll, preserving selection until geometry changes.
        let updated = TextMap(snapshot)
        map = updated
        guard address != snapshot.url || scale != snapshot.zoom || width != page.bounds.width else {
            return
        }
        clear()
        address = snapshot.url
        width = page.bounds.width
        scale = snapshot.zoom
        page.expose(updated)
    }

    func selectDocument() {
        if let length = map?.content.length, length > 0 {
            selection = NSRange(location: 0, length: length)
        }
    }

    func copySelection(to board: NSPasteboard) {
        guard let selectedText else { return }
        board.clearContents()
        board.setString(selectedText, forType: .string)
    }

    func find(_ query: String, backwards: Bool) -> String {
        guard let map, let page, let frame = try? page.snapshot() else { return "" }
        let hits = map.matches(query)
        guard !hits.isEmpty else {
            clear()
            return query.isEmpty ? "" : "No matches"
        }
        let initial = backwards ? hits.count - 1 : 0
        let index = selection.flatMap { hits.firstIndex(of: $0) }.map {
            ($0 + hits.count + (backwards ? -1 : 1)) % hits.count
        } ?? initial
        selection = hits[index]
        if let rect = map.rectangles(hits[index]).first.map(frame.viewRect), !bounds.contains(rect) {
            page.send("scroll", rect.midY - bounds.midY)
        }
        return "\(index + 1) of \(hits.count)"
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let selection, let frame = try? page?.snapshot(), let map else { return }
        NSColor.selectedTextBackgroundColor.withAlphaComponent(0.48).setFill()
        for rect in map.rectangles(selection) {
            frame.viewRect(rect).intersection(dirtyRect).fill()
        }
    }

    override func scrollWheel(with event: NSEvent) { page?.scrollWheel(with: event) }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(page)
        clear()
        dragged = false
        anchor = offset(event)
    }

    override func mouseDragged(with event: NSEvent) {
        dragged = true
        guard let anchor, let end = offset(event), end != anchor else {
            selection = nil
            return
        }
        selection = NSRange(location: min(anchor, end), length: abs(anchor - end))
    }

    override func mouseUp(with event: NSEvent) {
        // A commit can clear the anchor between press and release. Never
        // retarget the end of an old click onto a replacement link.
        if !dragged, anchor != nil { page?.mouseDown(with: event) }
        anchor = nil
    }

    private func offset(_ event: NSEvent) -> Int? {
        guard let frame = try? page?.snapshot(), let map else { return nil }
        let point = convert(event.locationInWindow, from: nil)
        let x = point.x / frame.zoom
        let y = point.y / frame.zoom + frame.scroll
        func distance(_ span: TextMap.Span) -> CGFloat {
            let rect = span.visible
            return hypot(max(rect.minX - x, x - rect.maxX, 0), max(rect.minY - y, y - rect.maxY, 0))
        }
        return map.spans.min { distance($0) < distance($1) }?.offset(at: x)
    }
}

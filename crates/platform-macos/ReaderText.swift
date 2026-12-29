import AppKit

final class ReaderText: NSView {
    private(set) weak var page: ReaderPage?
    private(set) var address: String?
    private var scale: CGFloat?
    private var width: CGFloat?
    private var map: TextMap?
    private var anchor: Int?
    #if LIVE_PATH
    private var press: LivePress?
    #endif
    /// Every find result, in document rectangles, for the page and its tab.
    private(set) var hits: [NSRect] = []
    var hitsChanged: ([CGFloat]) -> Void = { _ in }
    private var search: FindCursor? { didSet { mark() } }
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
        page?.retireElements()
        removeFromSuperview()
        page = nil
        map = nil
        address = nil
        clear()
    }

    func invalidateDocument() {
        clear()
        address = nil
        page?.retireElements()
    }

    func clear() {
        selection = nil
        anchor = nil
        #if LIVE_PATH
        press = nil
        #endif
        search = nil
    }

    func present(_ snapshot: ReaderSnapshot) -> String? {
        guard let page else { return nil }
        needsDisplay = true
        // Prefix measurements are scoped to one frame. Refresh the run
        // references on scroll, preserving selection until geometry changes.
        let updated = TextMap(snapshot)
        map = updated
        if search != nil { mark() }
        guard address != snapshot.url || scale != snapshot.zoom || width != page.bounds.width else {
            return nil
        }
        // Responsive reflow can change line breaks and hide matches.
        // Preserve the ordinal, never an offset into the previous string.
        let previous = address == snapshot.url ? search : nil
        clear()
        address = snapshot.url
        width = page.bounds.width
        scale = snapshot.zoom
        page.expose(updated)
        guard let previous else { return nil }
        let cursor = FindCursor(query: previous.query, map: updated, ordinal: previous.index)
        search = cursor
        selection = cursor.range
        return cursor.status
    }

    func selectDocument() {
        if let length = map?.content.length, length > 0 {
            search = nil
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
        if query.isEmpty {
            clear()
            return ""
        }
        var cursor: FindCursor
        if let current = search, current.query == query {
            cursor = current
            cursor.advance(backwards: backwards)
        } else {
            cursor = FindCursor(query: query, map: map, ordinal: backwards ? Int.max : 0)
        }
        search = cursor
        selection = cursor.range
        if let selection, let rect = map.rectangles(selection).first.map(frame.viewRect),
           !bounds.contains(rect) {
            page.send("scroll", rect.midY - bounds.midY)
        }
        return cursor.status
    }

    private func mark() {
        let found = search.flatMap { search in map.map { map in search.hits.flatMap(map.rectangles) } } ?? []
        guard found != hits else { return }
        hits = found
        needsDisplay = true
        hitsChanged(found.map(\.midY))
    }

    override func draw(_ dirtyRect: NSRect) {
        if let frame = try? page?.snapshot() {
            // The page looks the same in both appearances, and so does this.
            Tone.mark.withAlphaComponent(0.2).setFill()
            for rect in hits { frame.viewRect(rect).intersection(dirtyRect).fill() }
        }
        guard let selection, let frame = try? page?.snapshot(), let map else { return }
        for rect in map.rectangles(selection).map(frame.viewRect) {
            guard search != nil else {
                NSColor.selectedTextBackgroundColor.withAlphaComponent(0.48).setFill()
                rect.intersection(dirtyRect).fill()
                continue
            }
            FindMark.draw(page?.pixels(in: rect), in: rect)
        }
    }

    override func scrollWheel(with event: NSEvent) { page?.scrollWheel(with: event) }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(page)
        clear()
        dragged = event.clickCount > 1
        #if LIVE_PATH
        if page?.live.shown != nil {
            if !dragged { press = LivePress(page, event) }
            return
        }
        #endif
        if dragged, let point = location(event) {
            selection = map?.word(at: point)
            return
        }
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
        #if LIVE_PATH
        if let down = press {
            press = nil
            if !dragged, down == LivePress(page, event) { page?.mouseDown(with: event) }
            return
        }
        #endif
        if !dragged, anchor != nil { page?.mouseDown(with: event) }
        anchor = nil
    }

    private func offset(_ event: NSEvent) -> Int? {
        guard let point = location(event) else { return nil }
        return map?.offset(at: point)
    }

    private func location(_ event: NSEvent) -> NSPoint? {
        guard let frame = try? page?.snapshot() else { return nil }
        let point = convert(event.locationInWindow, from: nil)
        let x = point.x / frame.zoom
        let y = point.y / frame.zoom + frame.scroll
        return NSPoint(x: x, y: y)
    }
}

// Only UTF-16 offsets survive ordinary scrolling. Never keep the old
// frame's prefix callbacks while advancing through a long list of hits.
private struct FindCursor {
    let query: String
    let hits: [NSRange]
    private(set) var index: Int

    init(query: String, map: TextMap, ordinal: Int) {
        self.query = query
        hits = map.matches(query)
        index = min(ordinal, max(0, hits.count - 1))
    }

    var range: NSRange? { hits.isEmpty ? nil : hits[index] }
    var status: String { hits.isEmpty ? "No matches" : "\(index + 1) of \(hits.count)" }

    mutating func advance(backwards: Bool) {
        guard !hits.isEmpty else { return }
        index = (index + hits.count + (backwards ? -1 : 1)) % hits.count
    }
}

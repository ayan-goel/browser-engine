import AppKit

// A projection of Rust's painted text, in UTF-16 for AppKit selections. It has
// no hidden DOM content or independent layout. Soft wraps contribute a space.
// Text from a style rule stays out, so find, selection and copying skip it.
struct TextMap {
    struct Span {
        let run: ReaderSnapshot.Run
        let item: ReaderSnapshot.Item
        let paintIndex: Int
        var visible: NSRect { item.projected }
        let range: NSRange

        func x(at offset: Int) -> CGFloat {
            if offset == NSMaxRange(range) { return run.x + run.width }
            return run.x + run.width(ofPrefix: offset - range.location) * item.stretch
        }

        func offset(at x: CGFloat) -> Int {
            // Search grapheme boundaries to avoid splitting a combining sequence or
            // repeatedly measuring every prefix of a long proportional run on drag.
            var boundaries = [range.location]
            var end = range.location
            for character in run.text {
                end += character.utf16.count
                boundaries.append(end)
            }
            var low = 0
            var high = boundaries.count - 1
            while low < high {
                let mid = (low + high) / 2
                let center = (self.x(at: boundaries[mid]) + self.x(at: boundaries[mid + 1])) / 2
                if x < center { high = mid } else { low = mid + 1 }
            }
            return boundaries[low]
        }
    }

    let content: NSString
    let spans: [Span]
    private let paintOrder: [Int]?

    // Text runs follow document order. Leave non-text slots in place and
    // retain each original fragment index for hit testing and later frames.
    // Already ordered pages need no permutation on scroll.
    private static func readingIndices(_ items: [ReaderSnapshot.Item]) -> [Int]? {
        var previous = -1
        for item in items {
            guard let run = item.paint.run else { continue }
            if run < previous {
                let text = items.indices.filter { items[$0].paint.run != nil }
                let sorted = text.sorted { (items[$0].paint.run ?? 0) < (items[$1].paint.run ?? 0) }
                var order = Array(items.indices)
                for (slot, index) in zip(text, sorted) { order[slot] = index }
                return order
            }
            previous = run
        }
        return nil
    }

    init(_ frame: ReaderSnapshot) {
        var parts: [Span] = []
        let result = NSMutableString(capacity: 0)
        var prior: ReaderSnapshot.Run?
        var separated = false
        let order = Self.readingIndices(frame.scene.items)
        var previousIndex = -1
        for slot in frame.scene.items.indices {
            let paintIndex = order?[slot] ?? slot
            let item = frame.scene.items[paintIndex]
            guard !item.visible.isEmpty else { continue }
            guard let index = item.paint.run, frame.scene.runs.indices.contains(index) else { continue }
            let run = frame.scene.runs[index]
            // Generated text still occupies its place. Measure gaps against it
            // so an ornament inside a word cannot split the word.
            if let prior, run.y != prior.y || run.x > prior.x + prior.width + 0.5
                || paintIndex < previousIndex {
                separated = true
            }
            previousIndex = paintIndex
            prior = run
            if run.generated { continue }
            if separated, !parts.isEmpty { result.append(" ") }
            separated = false
            let range = NSRange(location: result.length, length: run.text.utf16.count)
            result.append(run.text)
            parts.append(Span(run: run, item: item, paintIndex: paintIndex, range: range))
        }
        spans = parts
        paintOrder = order == nil ? nil : parts.indices.sorted { parts[$0].paintIndex < parts[$1].paintIndex }
        content = result
    }

    func rectangles(_ range: NSRange) -> [NSRect] {
        spans.compactMap { part in
            let overlap = NSIntersectionRange(range, part.range)
            guard overlap.length > 0 else { return nil }
            var rect = part.run.bounds
            rect.origin.x = part.x(at: overlap.location)
            rect.size.width = part.x(at: NSMaxRange(overlap)) - rect.minX
            let clipped = rect.offsetBy(dx: 0, dy: part.item.shiftY).intersection(part.visible)
            return clipped.isEmpty ? nil : clipped
        }
    }

    func offset(at point: NSPoint) -> Int? {
        // Resolve ties from the last painted run. A held header can cover
        // body text after scrolling even if their document rows are disjoint.
        var nearest: Span?
        var distance = CGFloat.infinity
        for index in spans.indices.reversed() {
            let span = spans[paintOrder?[index] ?? index]
            let box = span.visible
            if box.contains(point) { return span.offset(at: point.x) }
            let dx = max(box.minX - point.x, point.x - box.maxX, 0)
            let dy = max(box.minY - point.y, point.y - box.maxY, 0)
            let candidate = hypot(dx, dy)
            if candidate < distance {
                distance = candidate
                nearest = span
            }
        }
        return nearest?.offset(at: point.x)
    }

    func word(at point: NSPoint) -> NSRange? {
        // Dragging may snap to a nearby run. A word gesture requires
        // actual text under the pointer and may cross an inline style edge.
        guard let index = spans.indices.last(where: { spans[paintOrder?[$0] ?? $0].visible.contains(point) })
        else { return nil }
        let span = spans[paintOrder?[index] ?? index]
        let offset = span.offset(at: point.x)
        var word: NSRange?
        content.enumerateSubstrings(
            in: NSRange(location: 0, length: content.length),
            options: [.byWords, .substringNotRequired]
        ) { _, range, _, stop in
            if NSMaxRange(range) < offset { return }
            if range.location <= offset { word = range }
            stop.pointee = true
        }
        return word
    }

    func matches(_ query: String) -> [NSRange] {
        guard !query.isEmpty else { return [] }
        var hits: [NSRange] = []
        var cursor = 0
        while cursor < content.length {
            let range = NSRange(location: cursor, length: content.length - cursor)
            let found = content.range(of: query, options: .caseInsensitive, range: range)
            guard found.location != NSNotFound, found.length > 0 else { break }
            hits.append(found)
            cursor = NSMaxRange(found)
        }
        return hits
    }
}

extension TextMap {
    struct Entry {
        var label: String
        let link: Int?
        var fragments: [Int]
        var generated = false

        // The tree survives scroll. Look up each fragment by its stable
        // display index until the next layout replaces the tree.
        func bounds(in frame: ReaderSnapshot) -> NSRect? {
            var box = NSRect.null
            for index in fragments {
                guard frame.scene.items.indices.contains(index) else { return nil }
                let item = frame.scene.items[index]
                guard generated || item.link == link else { return nil }
                box = box.union(item.projected)
            }
            return box.isNull ? nil : box
        }
    }

    func readingOrder(in frame: ReaderSnapshot) -> [Entry] {
        // A filled or decorated link can own many non-text items.
        // Prefer its actual text, falling back to its destination only
        // when the visible action has no text at all.
        let labeled = Set(spans.compactMap { $0.run.link })
        var result: [Entry] = []
        var owners: [Int: Int] = [:]
        let order = Self.readingIndices(frame.scene.items)
        for slot in frame.scene.items.indices {
            let index = order?[slot] ?? slot
            let item = frame.scene.items[index]
            guard !item.visible.isEmpty else { continue }
            let run = item.paint.run.flatMap { index in
                frame.scene.runs.indices.contains(index) ? frame.scene.runs[index] : nil
            }
            // CSS exposes generated text as text. It never names a link, so
            // a link that has nothing else falls back to its destination.
            if let run, run.generated {
                result.append(Entry(label: run.text, link: nil, fragments: [index], generated: true))
                guard let link = item.link, !labeled.contains(link) else { continue }
            }
            let text = run.flatMap { $0.generated ? nil : $0.text }
            if let link = item.link, frame.scene.links.indices.contains(link) {
                if text == nil && labeled.contains(link) { continue }
                if let owner = owners[link] {
                    if let text { result[owner].label += " " + text }
                    result[owner].fragments.append(index)
                } else {
                    owners[link] = result.count
                    result.append(Entry(label: text ?? frame.scene.links[link], link: link, fragments: [index]))
                }
            } else if let text {
                result.append(Entry(label: text, link: nil, fragments: [index]))
            }
        }
        return result
    }
}

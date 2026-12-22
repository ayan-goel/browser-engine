import AppKit

// A projection of Rust's painted text, in UTF-16 for AppKit selections. It has
// no hidden DOM content or independent layout. Soft wraps contribute a space.
struct TextMap {
    struct Span {
        let run: ReaderSnapshot.Run
        let visible: NSRect
        let range: NSRange

        func x(at offset: Int) -> CGFloat {
            return run.x + run.width(ofPrefix: offset - range.location)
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

    init(_ frame: ReaderSnapshot) {
        var parts: [Span] = []
        let result = NSMutableString(capacity: 0)
        for item in frame.scene.items where !item.visible.isEmpty {
            guard let index = item.paint.run, frame.scene.runs.indices.contains(index) else { continue }
            let run = frame.scene.runs[index]
            if let prior = parts.last?.run, run.y != prior.y || run.x > prior.x + prior.width + 0.5 {
                result.append(" ")
            }
            let range = NSRange(location: result.length, length: run.text.utf16.count)
            result.append(run.text)
            parts.append(Span(run: run, visible: item.visible, range: range))
        }
        spans = parts
        content = result
    }

    func rectangles(_ range: NSRange) -> [NSRect] {
        spans.compactMap { part in
            let overlap = NSIntersectionRange(range, part.range)
            guard overlap.length > 0 else { return nil }
            var rect = part.run.bounds
            rect.origin.x = part.x(at: overlap.location)
            rect.size.width = part.x(at: NSMaxRange(overlap)) - rect.minX
            return rect.intersection(part.visible)
        }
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

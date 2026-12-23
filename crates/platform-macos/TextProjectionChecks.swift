import AppKit

@MainActor
enum TextProjectionChecks {
    typealias Failure = ReaderChecks.Failure

    private static func sample(_ scroll: CGFloat) -> ReaderSnapshot {
        let box = NSRect(x: 0, y: 16, width: 40, height: 10)
        let held = max(0, scroll - 12)
        let run = ReaderSnapshot.Run(text: "a🇨🇦b", bounds: box, link: 0) { units in
            switch units {
            case 0: return 0
            case 1: return 5
            case 5: return 15
            case 6: return 20
            default: return -100
            }
        }
        let items: [ReaderSnapshot.Item] = [
            .init(visible: box, link: 0, paint: .init(run: nil), shiftY: held, stretch: 1),
            .init(visible: box, link: 0, paint: .init(run: 0), shiftY: held, stretch: 2),
            .init(visible: NSRect(x: 0, y: 40, width: 12, height: 8), link: 1,
                  paint: .init(run: nil), shiftY: scroll, stretch: 1),
            .init(visible: .zero, link: 2, paint: .init(run: nil), shiftY: 0, stretch: 1)
        ]
        return ReaderSnapshot(
            generation: 1, replacedDocument: false, url: "fixture://reader/index.html",
            title: "Geometry", canBack: false, canForward: false, scroll: scroll, zoom: 2,
            focus: nil, error: nil, pending: nil, failedAddress: nil, retry: 0,
            scene: .init(height: 200, links: ["text", "image", "hidden"], items: items, runs: [run]))
    }

    static func run() throws {
        for scroll: CGFloat in [0, 12, 30.5] {
            let frame = sample(scroll)
            let map = TextMap(frame)
            let flag = NSRange(location: 1, length: 4)
            let expected = NSRect(x: 20, y: max(8, (16 - scroll) * 2), width: 40, height: 20)
            guard map.matches("🇨🇦") == [flag],
                  map.rectangles(flag).map(frame.viewRect) == [expected],
                  map.offset(at: NSPoint(x: 18, y: expected.midY / 2 + scroll)) == 1,
                  map.offset(at: NSPoint(x: 22, y: expected.midY / 2 + scroll)) == 5 else {
                throw Failure("Sticky or stretched text lost a grapheme boundary")
            }
            let links = map.readingOrder(in: frame)
            guard links.count == 2, links[0].label == "a🇨🇦b", links[1].label == "image",
                  links[1].link == 1,
                  links[1].bounds(in: frame).map(frame.viewRect) == NSRect(x: 0, y: 80, width: 24, height: 16)
            else { throw Failure("An image link was lost, duplicated or exposed through a clip") }
        }
        // A retained node follows later frames without retaining a stale
        // generation's prefix callbacks or using the old overlay position.
        let first = sample(0)
        let next = sample(30)
        let held = TextMap(first).readingOrder(in: first)[0]
        guard held.bounds(in: next).map(next.viewRect)?.minY == 8 else {
            throw Failure("Accessible link stayed at its original position")
        }
        print("Text projection checks passed.")
    }
}

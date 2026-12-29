import AppKit

/// A remote page exposes checked pixels and hit regions, never the
/// underlying text map. Bind the gesture to a single displayed pixel.
struct LivePress: Equatable {
    let document, operation: UInt64
    let x, y: UInt16

    @MainActor
    init?(_ page: ReaderPage?, _ event: NSEvent) {
        guard let page, let frame = page.live.shown, page.bounds.width > 0 else { return nil }
        let point = page.convert(event.locationInWindow, from: nil)
        let scale = page.bounds.width / Double(frame.view.width)
        guard page.bounds.contains(point),
              let hit = frame.hit(point.x / scale, point.y / scale) else { return nil }
        document = frame.document
        (operation, x, y) = (hit.operation, hit.x, hit.y)
    }
}

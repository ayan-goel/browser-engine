import AppKit

final class ReaderPage: NSView {
    private let bridge = ReaderBridge()
    private var current: ReaderSnapshot?
    var onPresent: ((ReaderSnapshot) -> Void)?
    var onFailure: ((Error) -> Void)?

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    func snapshot() throws -> ReaderSnapshot {
        guard let current else { throw ReaderBridge.Failure.unavailable }
        return current
    }

    func open(_ address: String) {
        // The C boundary truncates at NUL. Reject the entire input through
        // the normal invalid-address path instead of opening a valid prefix.
        let invalid = address.utf8.count > 4096 || address.utf8.contains(0)
        send(invalid ? "open:" : "open:" + address)
    }

    func send(_ action: String, _ a: Double = 0, _ b: Double = 0) {
        do {
            let frame = try bridge.send(action, a, b)
            current = frame
            onPresent?(frame)
            needsDisplay = true
            window?.invalidateCursorRects(for: self)
        } catch {
            onFailure?(error)
        }
    }

    override func setFrameSize(_ newSize: NSSize) {
        let changed = newSize != frame.size
        super.setFrameSize(newSize)
        if changed && newSize.width > 0 && newSize.height > 0 {
            send("resize", newSize.width, newSize.height)
        }
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.textBackgroundColor.setFill()
        dirtyRect.fill()
        guard let current else { return }
        current.paint(dirtyRect)

        let height = current.scene.height * current.zoom
        if height > bounds.height {
            let thumb = max(25, bounds.height * bounds.height / height)
            let top = (bounds.height - thumb) * current.scroll * current.zoom / (height - bounds.height)
            let rect = NSRect(x: bounds.maxX - 8, y: top, width: 5, height: thumb)
            NSColor.tertiaryLabelColor.setFill()
            NSBezierPath(roundedRect: rect, xRadius: 2.5, yRadius: 2.5).fill()
        }
    }

    override func resetCursorRects() {
        guard let current else { return }
        for item in current.scene.items where item.link != nil && !item.visible.isEmpty {
            let box = current.viewRect(item.visible).intersection(visibleRect)
            if !box.isEmpty { addCursorRect(box, cursor: .pointingHand) }
        }
    }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        // The engine applies its scroll offset during hit testing. Sending
        // document positions here would map each click twice after scrolling.
        let point = convert(event.locationInWindow, from: nil)
        send("click", point.x, point.y)
    }

    override func scrollWheel(with event: NSEvent) {
        let pointsPerUnit: CGFloat = event.hasPreciseScrollingDeltas ? 1 : 24
        send("scroll", -event.scrollingDeltaY * pointsPerUnit)
    }

    override func keyDown(with event: NSEvent) {
        let page = max(1, bounds.height - 40)
        switch event.keyCode {
        case 48: send(event.modifierFlags.contains(.shift) ? "previous" : "next")
        case 36, 76: send("activate")
        case 125: send("scroll", 40)
        case 126: send("scroll", -40)
        case 116: send("scroll", -page)
        case 121: send("scroll", page)
        case 49: send("scroll", event.modifierFlags.contains(.shift) ? -page : page)
        case 115: send("scroll", -(current?.scroll ?? 0) * (current?.zoom ?? 1))
        case 119: send("scroll", (current?.scene.height ?? 0) * (current?.zoom ?? 1))
        default: super.keyDown(with: event)
        }
    }
}

extension ReaderSnapshot {
    func viewRect(_ rect: NSRect) -> NSRect {
        NSRect(x: rect.minX * zoom, y: (rect.minY - scroll) * zoom,
               width: rect.width * zoom, height: rect.height * zoom)
    }
}

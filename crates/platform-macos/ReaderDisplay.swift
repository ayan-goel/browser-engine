import AppKit

extension ReaderSnapshot {
    struct Rectangle: Decodable {
        let x, y, width, height: Double
        var rect: NSRect { NSRect(x: x, y: y, width: width, height: height) }
    }

    struct Item: Decodable {
        let bounds: Rectangle
        let clip: Rectangle?
        let link: Int?
        let paint: Paint

        var visible: NSRect {
            guard let clip else { return bounds.rect }
            return bounds.rect.intersection(clip.rect)
        }
    }

    struct Paint: Decodable {
        enum Kind: String, Decodable { case fill, text }
        let kind: Kind
        let run: Int?
        let color: UInt32?
        let underline: Bool?
    }

    func paint(_ dirtyRect: NSRect) {
        // AppKit owns backing scale. The document transform contains only
        // reader zoom and scroll, so it also works on a second display.
        NSGraphicsContext.saveGraphicsState()
        defer { NSGraphicsContext.restoreGraphicsState() }
        let transform = NSAffineTransform()
        transform.scale(by: zoom)
        transform.translateX(by: 0, yBy: -scroll)
        transform.concat()
        for item in scene.items where !item.visible.isEmpty && viewRect(item.visible).intersects(dirtyRect) {
            if let clip = item.clip {
                NSGraphicsContext.saveGraphicsState()
                clip.rect.clip()
            }
            draw(item)
            if item.clip != nil { NSGraphicsContext.restoreGraphicsState() }
        }
    }

    private func draw(_ item: Item) {
        let box = item.bounds.rect
        let color = item.paint.color.map { NSColor(rgba: $0) }
        switch item.paint.kind {
        case .fill:
            guard let color else { return }
            color.setFill()
            box.fill()
        case .text:
            guard let index = item.paint.run, scene.runs.indices.contains(index) else { return }
            let run = scene.runs[index]
            let text = run.text as NSString
            var attributes: [NSAttributedString.Key: Any] = [
                .font: run.font.font,
                .foregroundColor: color ?? (item.link == nil ? NSColor.labelColor : NSColor.linkColor),
            ]
            if item.paint.underline == true {
                attributes[.underlineStyle] = NSUnderlineStyle.single.rawValue
            }
            if let link = item.link, link == focus {
                NSColor.keyboardFocusIndicatorColor.withAlphaComponent(0.25).setFill()
                box.fill()
            }
            let y = box.midY - text.size(withAttributes: attributes).height / 2
            text.draw(at: NSPoint(x: box.minX, y: y), withAttributes: attributes)
        }
    }
}

private extension NSColor {
    convenience init(rgba: UInt32) {
        func channel(_ shift: Int) -> CGFloat { CGFloat((rgba >> shift) & 255) / 255 }
        self.init(srgbRed: channel(24), green: channel(16), blue: channel(8), alpha: channel(0))
    }
}

import AppKit

private class ReaderElement: NSAccessibilityElement {
    weak var page: ReaderPage?
    var entry: TextMap.Entry?

    override func accessibilityFrame() -> NSRect {
        // The same accessible node moves with scrolling and window movement.
        guard let page, let window = page.window, let frame = try? page.snapshot(),
              let documentRect = entry?.bounds(in: frame) else {
            return .zero
        }
        let rect = page.convert(frame.viewRect(documentRect), to: nil)
        return window.convertToScreen(rect)
    }
}

private final class ReaderLink: ReaderElement {
    var target = ""

    override func accessibilityPerformPress() -> Bool {
        // INVARIANT: A client can hold onto old actions after navigation or tab closure.
        // Only a link still in the attached page's current tree may navigate.
        guard let page, page.window != nil,
              page.accessibilityChildren()?.contains(where: { $0 as AnyObject === self }) == true
        else { return false }
        page.open(target)
        return true
    }
}

extension NSControl {
    func describe(_ label: String) {
        // AppKit exposes the cell, not this view, as the control's element.
        // A label on the view alone leaves a text field unnamed and lets a
        // button such as Remove be read without the address it removes.
        setAccessibilityLabel(label)
        cell?.setAccessibilityLabel(label)
    }
}

extension ReaderPage {
    func retireElements() {
        // A retained element must never project a new document's item at
        // the same index. Revoke its page before publishing a replacement.
        for case let element as ReaderElement in accessibilityChildren() ?? [] {
            element.page = nil
        }
        setAccessibilityChildren([])
    }

    func expose(_ map: TextMap) {
        retireElements()
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        var children: [NSAccessibilityElement] = []
        guard let frame = try? snapshot() else { return }
        for entry in map.readingOrder(in: frame) {
            let element: ReaderElement
            if let index = entry.link {
                let link = ReaderLink()
                link.target = frame.scene.links[index]
                link.setAccessibilityRole(.link)
                element = link
            } else {
                element = ReaderElement()
                element.setAccessibilityRole(.staticText)
                element.setAccessibilityValue(entry.label)
            }
            element.setAccessibilityParent(self)
            element.setAccessibilityLabel(entry.label)
            element.page = self
            element.entry = entry
            children.append(element)
        }
        setAccessibilityChildren(children)
    }
}

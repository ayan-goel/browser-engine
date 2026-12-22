import AppKit

private class ReaderElement: NSAccessibilityElement {
    weak var page: ReaderPage?
    var documentRect = NSRect.zero

    override func accessibilityFrame() -> NSRect {
        // The same accessible node moves with scrolling and window movement.
        guard let page, let window = page.window, let frame = try? page.snapshot() else {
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
    func expose(_ map: TextMap) {
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        var children: [NSAccessibilityElement] = []
        var offset = 0
        while offset < map.spans.count {
            let span = map.spans[offset]
            var label = span.run.text
            var bounds = span.visible
            offset += 1
            let element: ReaderElement
            if let index = span.run.link, let links = try? snapshot().scene.links,
               links.indices.contains(index) {
                // A wrapped link offers a single action in reading order.
                while offset < map.spans.count, map.spans[offset].run.link == index {
                    label += " " + map.spans[offset].run.text
                    bounds = bounds.union(map.spans[offset].visible)
                    offset += 1
                }
                let link = ReaderLink()
                link.target = links[index]
                link.setAccessibilityRole(.link)
                element = link
            } else {
                element = ReaderElement()
                element.setAccessibilityRole(.staticText)
                element.setAccessibilityValue(label)
            }
            element.setAccessibilityParent(self)
            element.setAccessibilityLabel(label)
            element.page = self
            element.documentRect = bounds
            children.append(element)
        }
        setAccessibilityChildren(children)
    }
}

import AppKit

extension Workflow {
    func expect(_ title: String, _ choices: [String]) {
        view.layoutSubtreeIfNeeded()
        #if ACTION_SHELL
        precondition(window.isVisible == ReaderApp.visible && !view.isHidden)
        #else
        precondition(!window.isVisible && !view.isHidden)
        #endif
        precondition(view.origin.stringValue == "fixture://reader")
        precondition(view.mode.stringValue == (privateWindow ? "Private window" : "Normal window"))
        precondition(view.heading.stringValue == title)
        precondition(view.buttons.map(\.title) == choices)
        precondition(view.buttons.allSatisfy { $0.isEnabled && $0.keyEquivalent != "\r" })
        precondition(view.origin.frame.maxX < view.mode.frame.minX)
        for item in view.subviews {
            precondition(!item.isHidden && view.bounds.contains(item.frame), "Clipped \(item)")
        }
    }

    func click(_ title: String, expecting status: String = "OK") {
        view.layoutSubtreeIfNeeded()
        guard let button = view.buttons.first(where: { $0.title == title }),
              button.isEnabled, !button.isHiddenOrHasHiddenAncestor else {
            preconditionFailure("Missing button \(title)")
        }
        button.performClick(nil)
        precondition(lastStatus == status, "\(title) returned \(lastStatus)")
    }

    func capture(_ name: String) {
        let appearances: [NSAppearance.Name] = [.aqua, .darkAqua]
        for width in [360, 480] {
            window.setContentSize(NSSize(width: width, height: 168))
            for appearance in appearances {
                window.appearance = NSAppearance(named: appearance)
                view.needsLayout = true
                expect(view.heading.stringValue, view.buttons.map(\.title))
                let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)!
                view.cacheDisplay(in: view.bounds, to: bitmap)
                let data = bitmap.representation(using: .png, properties: [:])!
                let style = appearance == .aqua ? "light" : "dark"
                let path = "target/fixture-actions/\(name)-\(width)-\(style).png"
                try! data.write(to: URL(fileURLWithPath: path), options: .atomic)
            }
        }
    }
}

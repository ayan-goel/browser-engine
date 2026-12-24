import AppKit

extension ActionHost {
    func press(_ selector: Selector) {
        func button(in view: NSView) -> NSButton? {
            if let button = view as? NSButton, button.action == selector { return button }
            for child in view.subviews {
                if let match = button(in: child) { return match }
            }
            return nil
        }
        let control = button(in: reader.window.contentView!)!
        precondition(control.isEnabled && !control.isHiddenOrHasHiddenAncestor)
        control.performClick(nil)
    }

    func submit(_ address: String) {
        reader.location.stringValue = address
        precondition(reader.location.sendAction(reader.location.action, to: reader.location.target))
    }

    func delivered(_ url: String) {
        // Let the real main-actor delivery finish inside fixture_run. A test
        // timeout fails closed without letting the borrowed fixture escape.
        let delivery = reader.page.lastDelivery!
        delivery.notify(queue: .main) { CFRunLoopStop(CFRunLoopGetMain()) }
        precondition(CFRunLoopRunInMode(.defaultMode, 10, false) == .stopped)
        let frame = try! reader.page.snapshot()
        precondition(frame.url == url && frame.pending == nil && frame.error == nil)
        precondition(reader.location.stringValue == url)
    }

    func capture(_ name: String) {
        let window = reader.window
        let root = window.contentView!
        let panel = flow.view
        let size = root.bounds.size
        defer {
            window.setContentSize(size)
            window.appearance = nil
            root.layoutSubtreeIfNeeded()
        }
        for width in [440, 940] {
            window.setContentSize(NSSize(width: width, height: 520))
            for mode in [NSAppearance.Name.aqua, .darkAqua] {
                window.appearance = NSAppearance(named: mode)
                root.layoutSubtreeIfNeeded()
                precondition(window.isVisible == ReaderApp.visible && !panel.isHiddenOrHasHiddenAncestor)
                let bounds = panel.convert(panel.bounds, to: root)
                // The panel spans the page column, never the tabs beside it.
                let column = CGFloat(width) - (reader.compactChrome ? 0 : TabRail.width)
                precondition(root.bounds.contains(bounds) && bounds.width == column)
                precondition(!bounds.intersects(reader.page.convert(reader.page.bounds, to: root)))
                precondition(!bounds.intersects(reader.location.convert(reader.location.bounds, to: root)))
                let bitmap = root.bitmapImageRepForCachingDisplay(in: root.bounds)!
                root.cacheDisplay(in: root.bounds, to: bitmap)
                for control in [reader.location, reader.compactChrome ? reader.tabsControl : reader.currentTab.button] {
                    requirePaint(control, in: root, bitmap: bitmap)
                }
                let data = bitmap.representation(using: .png, properties: [:])!
                let style = mode == .aqua ? "light" : "dark"
                // Launch Services does not inherit the build directory.
                // An attended test bundle lives beside its own capture folder.
                let root = ReaderApp.visible && Bundle.main.bundleURL.pathExtension == "app"
                    ? Bundle.main.bundleURL.deletingLastPathComponent()
                    : URL(fileURLWithPath: "target", isDirectory: true)
                let file = root.appendingPathComponent("actions-shell/\(name)-\(width)-\(style).png")
                try! data.write(to: file, options: .atomic)
            }
        }
    }

    private func requirePaint(_ control: NSView, in root: NSView, bitmap: NSBitmapImageRep) {
        // A panel can paint over earlier siblings despite disjoint frames.
        // Require variation within each control, independent of appearance.
        let box = control.convert(control.bounds, to: root)
        precondition(!box.isEmpty && root.bounds.contains(box))
        let scale = CGFloat(bitmap.pixelsWide) / root.bounds.width
        let top = Int((root.bounds.maxY - box.maxY) * scale)
        let bottom = Int((root.bounds.maxY - box.minY) * scale)
        let left = Int(box.minX * scale)
        let right = Int(box.maxX * scale)
        let first = bitmap.colorAt(x: left, y: top)
        for y in top..<bottom {
            for x in left..<right where bitmap.colorAt(x: x, y: y) != first { return }
        }
        print("Reader chrome obscured by action panel")
        exit(EXIT_FAILURE)
    }

    func handoff() -> NSButton {
        flow.click("Handoff")
        flow.expect("Allow a handoff to Mock Viewer?", ["Deny", "Allow Once"])
        return flow.view.buttons.last!
    }

    func stage() {
        flow.click("Save")
        flow.expect("Save a simulated download?", ["Deny", "Allow Once"])
        flow.click("Allow Once")
        flow.expect("Choose a destination", ["Cancel", "log.txt", "LOG.TXT"])
        flow.click("log.txt")
        flow.chunk()
        flow.expect("3 of 6 bytes", ["Cancel"])
    }

    func complete() {
        flow.chunk()
        flow.finish()
        flow.expect("Download complete", ["Reveal Details"])
        flow.click("Reveal Details")
        flow.expect("log.txt", [])
        precondition(flow.view.detail.stringValue == "6 bytes · Quarantined in memory")
    }
}

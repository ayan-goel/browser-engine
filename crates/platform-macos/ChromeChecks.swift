import AppKit

/// The tab column, its narrow form and the native window frame, without showing a window.
@MainActor
enum ChromeChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        let host = ReaderWindow(library: records.store)
        defer { host.window.close() }
        try checkFrame(host)
        try await checkCrowd(host)
        try await checkDrawer(host)
        print("Browser chrome checks passed.")
    }

    private static func settle(_ host: ReaderWindow, _ width: CGFloat, _ height: CGFloat) {
        host.window.setContentSize(NSSize(width: width, height: height))
        host.window.contentView?.layoutSubtreeIfNeeded()
    }

    private static func checkFrame(_ host: ReaderWindow) throws {
        let window = host.window
        guard window.styleMask.contains(.titled), let root = window.contentView, let frame = root.superview else {
            throw Failure("Not a native titled window")
        }
        frame.layoutSubtreeIfNeeded()
        for (width, height) in [(1052, 781), (440, 300)] {
            settle(host, CGFloat(width), CGFloat(height))
            frame.layoutSubtreeIfNeeded()
            let controls = root.descendants.filter { $0 is NSControl && !$0.isHiddenOrHasHiddenAncestor }
            for kind in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
                guard let native = window.standardWindowButton(kind), !native.isHidden else {
                    throw Failure("Missing native window button")
                }
                let box = native.convert(native.bounds, to: root)
                guard controls.allSatisfy({ !$0.convert($0.bounds, to: root).intersects(box) }) else {
                    throw Failure("A browser control covers a native window button")
                }
            }
            // The transparent title bar must let the first row receive clicks.
            let target = host.compactChrome ? host.tabsControl : host.back
            let point = target.convert(NSPoint(x: target.bounds.midX, y: target.bounds.midY), to: frame)
            guard frame.hitTest(point) === target else { throw Failure("Title bar swallowed a click") }
        }
    }

    private static func checkCrowd(_ host: ReaderWindow) async throws {
        settle(host, 1052, 781)
        let pages = [LibraryChecks.home, LibraryChecks.guide, LibraryChecks.color]
        for index in 1..<16 {
            host.newDocument()
            host.page.open(pages[index % 3])
            await host.page.settle()
        }
        settle(host, 1052, 781)
        try await ChromeCapture.pictures(host)
        let rows = host.rail.rows
        let chosen = host.currentTab.button
        guard rows.count == 16, rows.last === chosen, chosen.visibleRect.contains(chosen.bounds),
              rows.first?.visibleRect.intersects(rows[0].bounds) == false, rows.allSatisfy({ $0.frame.height >= 44 }),
              rows.allSatisfy({ $0.detail != nil }), !host.rail.above.isHidden, host.rail.below.isHidden,
              host.rail.above.stringValue == "\(rows.filter { !$0.visibleRect.intersects($0.bounds) }.count) more above",
              // Only whole tabs may show, so none is cut at either edge.
              rows.allSatisfy({ !$0.visibleRect.intersects($0.bounds) || $0.visibleRect.contains($0.bounds) }) else {
            let seen = rows.map { Int($0.visibleRect.intersection($0.bounds).height) }, whole = rows.map { Int($0.bounds.height) }
            throw Failure("Crowded tabs are cut or miscounted: \(seen) of \(whole), \(host.rail.above.stringValue)")
        }
        for dark in [false, true] { try ChromeCapture.save(host, "crowded", width: 1052, height: 781, dark: dark) }
        rows[1].performClick(nil)
        guard host.currentTab.button === rows[1], rows[1].state == .on, chosen.state == .off,
              rows[1].visibleRect.contains(rows[1].bounds),
              rows[1].frame.contains(host.rail.close.frame), host.rail.close.frame.height >= 44,
              host.rail.below.isHidden == false, host.rail.below.stringValue.hasSuffix("more below") else {
            throw Failure("Rail click missed its tab")
        }
        while host.tabCount > 3 { host.rail.close.performClick(nil) }
        guard host.rail.rows.count == 3, rows[1].superview == nil else { throw Failure("Closed tab stayed in the rail") }
    }

    private static func checkDrawer(_ host: ReaderWindow) async throws {
        settle(host, 1052, 781)
        let wide = host.page.bounds.width
        host.toggleRail()
        settle(host, 1052, 781)
        guard host.compactChrome, host.rail.isHidden, host.page.bounds.width == wide + TabRail.width else {
            throw Failure("Hidden rail kept its column")
        }
        host.toggleRail()
        settle(host, 440, 744)
        guard host.compactChrome, host.rail.isHidden, host.page.bounds.width == 440 else {
            throw Failure("Compact window reserved space for the rail")
        }
        host.tabsControl.performClick(nil)
        settle(host, 440, 744)
        guard host.drawerOpen, !host.rail.isHidden, host.window.firstResponder === host.currentTab.button,
              host.page.bounds.width == 440, host.rail.isAccessibilityModal() else {
            throw Failure("Drawer did not open over the page")
        }
        try await ChromeCapture.pictures(host)
        for dark in [false, true] { try ChromeCapture.save(host, "drawer", width: 440, height: 744, dark: dark) }
        host.rail.rows[0].performClick(nil)
        guard !host.drawerOpen, host.rail.isHidden, host.currentTab.button === host.rail.rows[0],
              host.window.firstResponder === host.page else { throw Failure("Choosing a tab left the drawer open") }
        host.tabsControl.performClick(nil)
        try FocusChecks.key(host.window, 53, "\u{1b}")
        guard !host.drawerOpen, host.tabCount == 3 else { throw Failure("Escape did not close the drawer") }
        settle(host, 1052, 781)
        guard !host.compactChrome, !host.rail.isHidden else { throw Failure("Rail did not return") }
    }
}

extension NSView {
    var descendants: [NSView] { subviews.flatMap { [$0] + $0.descendants } }
}

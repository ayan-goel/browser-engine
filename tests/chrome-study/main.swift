import AppKit

@MainActor
func verifyStudy() async throws {
    let panel = StudyWindow()
    let window = NSWindow(contentRect: .init(x: 0, y: 0, width: 1044, height: 781),
                          styleMask: .borderless, backing: .buffered, defer: false)
    // A screenshot must never raise a window or consult the operator's Library.
    window.isRestorable = false
    window.contentView = panel
    try await panel.prepare()
    let original = try panel.page.snapshot().url
    precondition(original == "fixture://reader/color.html")
    for dark in [false, true] {
        window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
        for (width, height, count, privacy, error, kind) in [
            (1044, 781, 3, false, false, "reading"),
            (940, 730, 16, false, false, "crowded"),
            (440, 744, 4, true, true, "retry"),
            (440, 300, 16, true, false, "minimum")
        ] {
            window.setContentSize(.init(width: width, height: height))
            panel.configure(dark: dark, count: count, privateMode: privacy, error: error)
            panel.layoutSubtreeIfNeeded()
            let compact = width < 900
            let bar: CGFloat = compact ? 96 : 56
            let expected = NSRect(x: compact ? 0 : 224, y: bar + (error ? 73 : 0),
                                  width: CGFloat(width) - (compact ? 0 : 224),
                                  height: CGFloat(height) - bar - (error ? 73 : 0))
            precondition(!window.isVisible && panel.page.frame == expected)
            precondition(panel.tabs.isHidden == compact && panel.library.isHidden == privacy)
            precondition(panel.toggle.isHidden == compact)
            precondition(panel.address.stringValue == original)
            precondition(panel.address.intrinsicContentSize.width <= panel.address.bounds.width)
            precondition(panel.status.stringValue == (privacy ? "Private · Offline" : "Offline"))
            precondition(panel.issue.isHidden != error)
            for view in panel.subviews where view !== panel.page && !view.isHidden {
                precondition(panel.bounds.contains(view.frame) && !expected.intersects(view.frame))
            }
            let frame = try panel.page.snapshot()
            precondition(frame.pending == nil && frame.error == nil && frame.url == original)
            let bitmap = panel.bitmapImageRepForCachingDisplay(in: panel.bounds)!
            panel.cacheDisplay(in: panel.bounds, to: bitmap)
            let output = URL(fileURLWithPath: "target/chrome-study", isDirectory: true)
            let name = kind + (dark ? "-dark" : "-light") + ".png"
            try bitmap.representation(using: .png, properties: [:])!
                .write(to: output.appendingPathComponent(name), options: .atomic)
            print("Captured", name, bitmap.pixelsWide, bitmap.pixelsHigh)
        }
    }
    // Preserve the viewport and committed URL while collapsing the rail.
    window.setContentSize(.init(width: 1044, height: 781))
    panel.configure(dark: true, count: 3, privateMode: false, error: false)
    for hidden in [true, false] {
        panel.toggle.performClick(nil)
        panel.layoutSubtreeIfNeeded()
        precondition(panel.tabs.isHidden == hidden)
        precondition(panel.page.frame.width == (hidden ? 1044 : 820))
        let current = try panel.page.snapshot()
        precondition(current.url == original && current.pending == nil)
    }
    // A fragment is local to this document. It exercises truncation
    // without inventing another route or changing the allowed resources.
    let key = original + "#" + String(repeating: "section", count: 18)
    panel.page.open(key)
    window.setContentSize(.init(width: 440, height: 300))
    panel.configure(dark: false, count: 3, privateMode: false, error: false)
    panel.layoutSubtreeIfNeeded()
    precondition(panel.address.stringValue == key && panel.address.lineBreakMode == .byTruncatingTail)
    precondition(panel.address.intrinsicContentSize.width > panel.address.bounds.width)
    let origin = NSAttributedString(attributedString: panel.address.attributedStringValue)
        .attributedSubstring(from: NSRange(location: 0, length: "fixture://reader".utf16.count))
    precondition(origin.size().width + 16 < panel.address.bounds.width)
    precondition(!window.isVisible)
    print("Verified overlay separation, identity and sidebar reflow")
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
Task { @MainActor in
    do {
        try await verifyStudy()
        exit(0)
    } catch {
        fputs("Offscreen chrome comparison failed.\n", stderr)
        exit(1)
    }
}
app.run()

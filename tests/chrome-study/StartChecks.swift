import AppKit

@MainActor
func checkCollection(in window: NSWindow) async throws {
    // Each study window has its own reader and never opens a profile store.
    let panel = StudyWindow()
    window.contentView = panel
    try await panel.prepare()
    for (width, height, dark, privacy, name) in [
        (1044, 781, false, false, "start-light"),
        (1044, 781, true, true, "start-private"),
        (440, 744, true, true, "start-compact"),
        (440, 300, false, false, "start-minimum")
    ] {
        window.setContentSize(.init(width: width, height: height))
        window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
        panel.configure(dark: dark, count: 2, privateMode: privacy, error: false)
        let before = panel.page
        panel.newTab.performClick(nil)
        guard let collection = panel.collection else { preconditionFailure("Missing chapter picker") }
        precondition(before.isHidden && collection.frame == before.frame)
        precondition(panel.address.stringValue == "Open a local page")
        precondition(panel.library.isHidden == privacy && !window.isVisible)
        precondition(collection.rows.count == 3 && collection.rows.allSatisfy {
            collection.bounds.contains($0.frame) && $0.bounds.height >= 44 && $0.isEnabled
        })
        for (i, row) in collection.rows.enumerated() {
            precondition(row.accessibilityLabel() == Chapter.allCases[i].title)
            if i > 0 { precondition(row.frame.minY >= collection.rows[i - 1].frame.maxY) }
        }
        try capture(panel, name: name)
        if width == 1044 {
            panel.toggle.performClick(nil)
            precondition(collection.frame == panel.page.frame && collection.bounds.width == 1044)
            panel.toggle.performClick(nil)
        }
        // A queued action from an already dismissed collection must not
        // replace the current document, even with a valid chapter number.
        let stale = collection.rows[0]
        guard let close = panel.closePicker else { preconditionFailure("Missing close action") }
        close.performClick(nil)
        precondition(panel.page === before && !before.isHidden && panel.loading == nil)
        panel.newTab.performClick(nil)
        let fresh = panel.collection
        close.performClick(nil)
        stale.performClick(nil)
        precondition(fresh != nil && panel.collection === fresh && panel.loading == nil)
        panel.closePicker!.performClick(nil)
        precondition(panel.page === before && !before.isHidden && panel.loading == nil)
        precondition(panel.address.stringValue == "fixture://reader/color.html")
    }
    window.setContentSize(.init(width: 1044, height: 781))
    panel.configure(dark: false, count: 2, privateMode: false, error: false)
    for chapter in Chapter.allCases {
        panel.newTab.performClick(nil)
        let old = panel.page
        let picker = panel.collection!
        picker.rows[chapter.rawValue].performClick(nil)
        guard let pending = panel.loading, let delivery = pending.lastDelivery else {
            preconditionFailure("Missing local navigation")
        }
        precondition(old.isHidden && picker.rows.allSatisfy { !$0.isEnabled })
        precondition(panel.address.stringValue == "Open a local page")
        await waitForChapter(delivery)
        let frame = try panel.page.snapshot()
        precondition(panel.page === pending && !panel.page.isHidden && panel.collection == nil)
        precondition(frame.url == chapter.url && frame.title == chapter.title)
        precondition(panel.address.stringValue == frame.url && !window.isVisible)
    }

    panel.newTab.performClick(nil)
    let retained = panel.page
    panel.collection!.rows[1].performClick(nil)
    let retired = panel.loading!.lastDelivery!
    panel.dismissCollection()
    await waitForChapter(retired)
    precondition(panel.page === retained && panel.address.stringValue == Chapter.color.url)
    precondition(!window.isVisible)
    print("Three local chapters committed and stale inputs and deliveries were ignored")
}

private func waitForChapter(_ delivery: DispatchGroup) async {
    await withCheckedContinuation { continuation in
        delivery.notify(queue: .main) { continuation.resume() }
    }
}

@MainActor
func capture(_ panel: StudyWindow, name: String) throws {
    panel.layoutSubtreeIfNeeded()
    let bitmap = panel.bitmapImageRepForCachingDisplay(in: panel.bounds)!
    panel.cacheDisplay(in: panel.bounds, to: bitmap)
    let output = URL(fileURLWithPath: "target/chrome-study", isDirectory: true)
    try bitmap.representation(using: .png, properties: [:])!
        .write(to: output.appendingPathComponent(name + ".png"), options: .atomic)
    print("Captured", name, bitmap.pixelsWide, bitmap.pixelsHigh)
}

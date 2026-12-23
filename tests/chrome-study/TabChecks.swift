import AppKit

@MainActor
func checkTabs(in window: NSWindow, privateMode: Bool) async throws {
    window.setContentSize(.init(width: 1044, height: 781))
    window.appearance = NSAppearance(named: privateMode ? .darkAqua : .aqua)
    let panel = StudyWindow()
    window.contentView = panel
    try await panel.prepare()
    panel.beginTabs(privateMode: privateMode)
    let color = panel.page
    for chapter in [Chapter.index, .guide] {
        panel.newTab.performClick(nil)
        panel.collection!.rows[chapter.rawValue].performClick(nil)
        try await delivered(panel.loading!)
        precondition(panel.address.stringValue == chapter.url)
    }
    precondition(panel.tabButtons.count == 3 && panel.library.isHidden == privateMode)
    let guide = panel.page
    let stale = panel.tabButtons[0]
    let staleClose = panel.closeTab!
    panel.tabButtons[1].performClick(nil)
    let index = panel.page
    precondition(index !== color && index !== guide && panel.address.stringValue == Chapter.index.url)
    index.send("zoom-in")
    index.send("scroll", 120)
    let original = try index.snapshot()
    precondition(original.scroll > 0 && original.zoom > 1)
    stale.performClick(nil)
    staleClose.performClick(nil)
    precondition(panel.page === index && panel.tabButtons.count == 3)
    panel.tabButtons[0].performClick(nil)
    precondition(panel.page === color && index.superview == nil && guide.superview == nil)
    let other = try color.snapshot()
    precondition(other.zoom == 1 && other.scroll == 0)
    panel.tabButtons[1].performClick(nil)
    let restored = try index.snapshot()
    precondition(panel.page === index && restored.scroll == original.scroll && restored.zoom == original.zoom)

    // Delivery is scheduled on the main actor. Select another tab before
    // yielding so this completion must be handled in the background.
    index.open("guide.html")
    panel.tabButtons[0].performClick(nil)
    try await delivered(index)
    precondition(panel.page === color && panel.address.stringValue == Chapter.color.url)
    precondition(panel.tabButtons[1].accessibilityLabel() == Chapter.guide.title)
    panel.tabButtons[1].performClick(nil)
    precondition(panel.page === index && panel.address.stringValue == Chapter.guide.url)
    panel.closeTab!.performClick(nil)
    precondition(panel.page === guide && panel.tabButtons.count == 2)
    precondition(panel.address.stringValue == Chapter.guide.url && index.superview == nil)
    panel.tabButtons[0].performClick(nil)
    precondition(panel.page === color && panel.address.stringValue == Chapter.color.url)
    try capture(panel, name: privateMode ? "tabs-private" : "tabs-light")
    // Same-document commits have no delivery and must update the
    // address without resetting the chapter badge or changing tabs.
    color.open("#folio")
    precondition(panel.address.stringValue == Chapter.color.url + "#folio")
    panel.tabButtons[1].performClick(nil)
    panel.tabButtons[0].performClick(nil)
    precondition(panel.page === color && panel.address.stringValue == Chapter.color.url + "#folio")

    // A click on the existing rail abandons the pending chapter preview.
    panel.newTab.performClick(nil)
    panel.collection!.rows[0].performClick(nil)
    let preview = panel.loading!
    panel.tabButtons[1].performClick(nil)
    try await delivered(preview)
    precondition(panel.page === guide && panel.collection == nil && panel.loading == nil)
    precondition(panel.count == 2 && panel.address.stringValue == Chapter.guide.url)
    panel.tabButtons[0].performClick(nil)
    color.open("index.html")
    let pending = try color.snapshot()
    precondition(pending.pending != nil && panel.address.stringValue == Chapter.color.url + "#folio")
    panel.closeTab!.performClick(nil)
    try await delivered(color)
    let retired = try color.snapshot()
    precondition(retired.url == Chapter.color.url + "#folio" && color.superview == nil)
    precondition(panel.address.stringValue == Chapter.guide.url)
    precondition(panel.page === guide && panel.count == 1 && panel.closeTab == nil)
    precondition(panel.library.isHidden == privateMode && !window.isVisible)
    print("Verified tab identity, geometry, stale controls and background delivery", privateMode)
}

@MainActor
private func delivered(_ page: ReaderPage) async throws {
    guard let delivery = page.lastDelivery else { throw ReaderBridge.Failure.unavailable }
    await withCheckedContinuation { continuation in
        delivery.notify(queue: .main) { continuation.resume() }
    }
    let current = try page.snapshot()
    precondition(current.pending == nil && current.error == nil)
}

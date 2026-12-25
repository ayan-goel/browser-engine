import AppKit

/// Pictures of open pages: what they copy, when they change and when they go.
@MainActor
enum MiniatureChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        let host = ReaderWindow(library: records.store)
        defer { host.window.close() }
        try await checkContents(host)
        try await checkCrowding(host)
        try await checkClose(host)
        try await checkPrivate()
        print("Page miniature checks passed.")
    }

    private static func settle(_ host: ReaderWindow, _ width: CGFloat = 1052, _ height: CGFloat = 781) async throws {
        host.window.setContentSize(NSSize(width: width, height: height))
        try await ChromeCapture.pictures(host)
    }

    private static func checkContents(_ host: ReaderWindow) async throws {
        try await settle(host)
        let row = host.currentTab.button
        let frame = try host.page.snapshot()
        guard let first = row.sketch, first.page.height == frame.scene.height, first.page.width == host.page.bounds.width,
              first.top == 0, first.image?.width == 232, let view = row.view,
              view.lowerBound == 0, view.upperBound == host.page.bounds.height else {
            throw Failure("Miniature does not match the page beside it")
        }
        // Scrolling moves the frame over the same picture.
        let painted = host.miniatures.painted
        host.page.send("scroll", 200)
        row.move(0)
        guard try host.page.snapshot().scroll == 0 else { throw Failure("Dragging the miniature missed the page") }
        row.move(300)
        await Sketch.settle()
        guard row.sketch === first, host.miniatures.painted == painted, row.view?.lowerBound == 300 else {
            throw Failure("A scroll painted the page again")
        }
        row.move(0)
        // A new layout or document replaces it. A pending page does not.
        host.page.open(LibraryChecks.guide)
        guard row.sketch === first, row.waiting else { throw Failure("A pending page changed the miniature") }
        await host.page.settle()
        // The commit and the check share a turn, so the old picture is still up.
        guard row.sketch !== first || row.stale else { throw Failure("The last page's picture passed for the new one") }
        try await ChromeCapture.until("the next page's picture") { row.sketch !== first }
        let guide = row.sketch
        let tall = CGFloat(try host.page.snapshot().scene.height)
        guard guide?.page.height == tall else { throw Failure("Miniature kept the old page") }
        host.window.setContentSize(NSSize(width: 900, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try await ChromeCapture.until("a picture at the new width") { row.sketch?.page.width == host.page.bounds.width }
        // A long page is painted in bands around the reader's place.
        host.window.setContentSize(NSSize(width: 440, height: 300))
        host.window.contentView?.layoutSubtreeIfNeeded()
        host.page.open(LibraryChecks.home)
        await host.page.settle()
        for _ in 0..<12 { host.larger() }
        host.page.send("scroll", 100_000)
        try await ChromeCapture.until("the last band") {
            guard let sketch = row.sketch, let view = row.view else { return false }
            return sketch.top > 0 && sketch.top <= row.first && view.upperBound <= sketch.page.height + 1
        }
        host.actualSize()
        host.page.send("scroll", -100_000)
        try await settle(host)
        print("Largest miniature \(host.miniatures.bytes) bytes")
    }

    private static func checkCrowding(_ host: ReaderWindow) async throws {
        let pages = [LibraryChecks.home, LibraryChecks.guide, LibraryChecks.color]
        func forms() -> [CGFloat] {
            host.rail.rows.map { if case .picture(let height) = $0.form { return height } else { return 0 } }
        }
        func add(until count: Int) async throws {
            while host.tabCount < count {
                host.newDocument()
                host.page.open(pages[host.tabCount % 3])
                await host.page.settle()
            }
            try await settle(host)
            guard host.rail.rows.allSatisfy({ $0.frame.height >= 44 }), host.rail.newTab.frame.maxY <= host.rail.bounds.height,
                  host.currentTab.button.visibleRect.contains(host.currentTab.button.bounds) else {
                throw Failure("Crowded tabs lost a target at \(count)")
            }
        }
        try await add(until: 3)
        guard zip(host.rail.rows, forms()).allSatisfy({ $0.whole == $1 }) else { throw Failure("Pages were cut with room to spare") }
        host.rail.rows[0].performClick(nil)
        try await settle(host)
        for dark in [false, true] { try ChromeCapture.save(host, "reading", width: 1052, height: 781, dark: dark) }
        try await settle(host, 440, 744)
        for dark in [false, true] { try ChromeCapture.save(host, "narrow", width: 440, height: 744, dark: dark) }
        try await settle(host)
        host.rail.rows[2].performClick(nil)
        try await add(until: 6)
        let tops = forms()
        guard tops.last == host.currentTab.button.whole, tops.dropLast().allSatisfy({ $0 >= 28 }),
              tops.dropLast().contains(where: { $0 < 90 }) else { throw Failure("Page tops are missing: \(tops)") }
        for dark in [false, true] { try ChromeCapture.save(host, "tabs-tops", width: 1052, height: 781, dark: dark) }
        try await add(until: 16)
        let titles = forms()
        guard titles.dropLast().allSatisfy({ $0 == 0 }), titles.last == host.currentTab.button.whole else {
            throw Failure("Titles did not replace the page tops: \(titles)")
        }
        guard host.miniatures.bytes <= Miniatures.budget else { throw Failure("Pictures exceed their budget") }
        print("Sixteen miniatures \(host.miniatures.bytes) bytes")
        for dark in [false, true] { try ChromeCapture.save(host, "tabs-titles", width: 1052, height: 781, dark: dark) }
    }

    private static func checkClose(_ host: ReaderWindow) async throws {
        weak var sketch: Sketch?
        let row = host.currentTab.button
        autoreleasepool {
            sketch = row.sketch
            host.closeTab()
        }
        guard row.sketch == nil, sketch == nil else { throw Failure("A closed tab kept its picture") }
        // A picture that finishes after its tab closed has nowhere to go.
        host.newDocument()
        host.page.open(LibraryChecks.color)
        await host.page.settle()
        let late = host.currentTab.button
        host.closeTab()
        await Sketch.settle()
        guard late.sketch == nil else { throw Failure("A late picture reached a closed tab") }
        while host.tabCount > 1 { host.closeTab() }
    }

    private static func checkPrivate() async throws {
        let host = ReaderWindow(privateMode: true)
        defer { host.window.close() }
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        for address in [LibraryChecks.color, LibraryChecks.guide] {
            host.newDocument()
            host.page.open(address)
            await host.page.settle()
        }
        host.window.contentView?.layoutSubtreeIfNeeded()
        await Sketch.settle()
        guard host.miniatures.painted == 0, host.rail.rows.allSatisfy({ $0.sketch == nil && $0.form == .title }),
              host.rail.rows.allSatisfy({ $0.frame.height >= 44 }) else { throw Failure("A private page was pictured") }
        try ChromeCapture.save(host, "private-tabs", width: 1052, height: 781)
    }
}

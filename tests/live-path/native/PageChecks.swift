import AppKit

/// A page in the candidate's shape: address, commit, pixels and movement.
@MainActor
final class PageChecks: LiveCase {
    init() { super.init(start: true) }

    func run() async throws {
        try await firstLoad()
        try await movement()
        try await view()
        try await density()
        try await bundledPages()
        try await tabs()
        host.window.close()
        try await Self.settled()
        print("Loaded, moved, scrolled, resized and crossed to bundled pages")
    }

    private func firstLoad() async throws {
        try require(host.currentTab.showsStart && host.location.stringValue.isEmpty, "start page")
        submit("fixture.test")
        // Nothing about the tab may change before the commit.
        try require(host.currentTab.showsStart && host.currentTab.name == "New Tab", "start left early")
        try require(loading == "Loading https://fixture.test/", "pending label")
        try require(host.location.stringValue.isEmpty && !host.back.isEnabled, "pending address shown as committed")
        try require(host.toolbar.reload.toolTip == "Stop", "no Stop control")
        try await until("first commit") { try !host.currentTab.showsStart || frame.error != nil }
        try require(try frame.url == Self.site + "/" && frame.title == Self.title, "wrong commit")
        try require(host.location.stringValue == Self.site + "/" && host.currentTab.name == Self.title, "address row")
        try require(loading == nil && issue == nil, "leftover notice")
        try require(host.toolbar.reload.toolTip == "Reload", "no Reload control")
        // One request per part, in the page's order. The child's own ledger
        // would have ended it on any other.
        try require(hub.opened == [Self.site + "/"] && hub.fetched == ["style.css", "logo.png"], "requests")
        try await Self.settled()
        try await miniature()
        try capture("live-page")
        try ink()
        try capture("live-page-dark", dark: true)
        try capture("live-page-compact", width: 480)
        host.window.appearance = nil
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
    }

    /// The tab's picture comes from this page's own frames. The home page is
    /// still loaded below, and its picture under this address would be a lie.
    private func miniature() async throws {
        let row = host.currentTab.button, opens = hub.opened.count
        try await until("live miniature") { host.miniatures.idle && row.sketch != nil && !row.stale }
        guard let sketch = row.sketch, let image = sketch.image else { throw LiveFault("no miniature") }
        let height = CGFloat(try frame.scene.height)
        try require(sketch.page.height == height && image.width == 232, "miniature of another page")
        let pixels = NSBitmapImageRep(cgImage: image)
        guard let corner = pixels.colorAt(x: 2, y: 2) else { throw LiveFault("no miniature pixels") }
        let color = [corner.redComponent, corner.greenComponent, corner.blueComponent].map { Int(($0 * 255).rounded()) }
        try require(zip(color, [0xf3, 0xf1, 0xea]).allSatisfy { abs($0 - $1) <= 3 }, "miniature color \(color)")
        try require(hub.opened.count == opens, "a miniature asked for a page")
    }

    /// The sheet's page color, its table heading and the logo's own colors
    /// can only come from the three delivered parts.
    private func ink() throws {
        let image = try drawn()
        var seen = Set<[Int]>()
        for y in stride(from: 0, to: image.pixelsHigh, by: 2) {
            for x in stride(from: 0, to: image.pixelsWide, by: 2) { color(image, x, y).map { _ = seen.insert($0) } }
        }
        for (name, wanted) in [("sheet", [0xf3, 0xf1, 0xea]), ("table", [0xdf, 0xe6, 0xdc]), ("logo", [0xee, 0xb2, 0x8b])] {
            try require(seen.contains(wanted), "no \(name) color, nearest \(nearest(wanted, seen))")
        }
    }

    private func nearest(_ wanted: [Int], _ seen: Set<[Int]>) -> [Int] {
        func distance(_ color: [Int]) -> Int { zip(color, wanted).map { abs($0 - $1) }.reduce(0, +) }
        return seen.min { distance($0) < distance($1) } ?? []
    }

    private func movement() async throws {
        let opens = hub.opened.count
        // The redirect ends at the page's own address, which alone is shown.
        try await load("/moved")
        // It led back to the visible page, so history gains no copy of it.
        try require(try frame.url == Self.site + "/" && !host.back.isEnabled, "redirect")
        try require(hub.opened.count == opens + 1, "a redirect opened twice")
        try await load("/heavy")
        try require(host.back.isEnabled && !host.forward.isEnabled, "no way back")
        let asked = hub.opened.count
        host.goBack()
        try await until("back") { try frame.url == Self.site + "/" }
        try require(try frame.pending == nil && host.forward.isEnabled && !host.back.isEnabled, "back")
        try require(hub.opened.count == asked, "back asked the server again")
        // The page names three parts elsewhere. Its scan drops them, and
        // the sheet that redirects elsewhere is left out by the child.
        let parts = hub.fetched
        try await load("/foreign", title: "Foreign parts")
        try require(hub.fetched == parts + ["moved.css", "logo.png"], "foreign parts asked for")
        try await load("/heavy")
        host.refresh()
        try require(loading == "Loading https://fixture.test/heavy", "reload label")
        try await until("reload") { try frame.pending == nil }
        try require(try frame.error == nil && frame.url == Self.site + "/heavy", "reload")
        try await Self.settled()
    }

    private func view() async throws {
        try await load("/")
        host.window.setContentSize(NSSize(width: 700, height: 300))
        host.window.contentView?.layoutSubtreeIfNeeded()
        // Each view height has its own bands and extent. Wait for them.
        try await until("frame at the new size") { try frame.scene.height < 600 }
        try await Self.settled()
        let top = try pixels()
        host.page.send("scroll", 150)
        try await Self.settled()
        try require(try frame.scroll > 50, "scroll \(try frame.scroll) of \(try frame.scene.height)")
        try await until("scrolled band") { try pixels() != top }
        for _ in 0..<5 { host.larger() }
        try require(try abs(frame.zoom - 1.5) < 0.02, "zoom")
        host.actualSize()
        host.page.send("scroll", -1000)
        try require(try frame.scroll == 0, "clamp")
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try await Self.settled()
        // Find the page's one link by its effect. Clicks elsewhere do nothing.
        let opens = hub.opened.count
        let x = (host.page.bounds.width - 640) / 2 + 60
        for y in stride(from: 60.0, to: 700, by: 6) where hub.opened.count == opens { host.page.send("click", x, y) }
        if hub.opened.count == opens { try capture("live-no-link") }
        try require(hub.opened.count == opens + 1 && hub.opened.last == Self.site + "/again.html", """
            link at \(x) of \(host.page.bounds), scroll \(try frame.scroll), zoom \(try frame.zoom), \(try frame.error ?? "")
            """)
        try await until("link load") { try frame.pending == nil }
        try require(try frame.url == Self.site + "/again.html" && frame.error == nil, "link commit")
        try await Self.settled()
    }

    /// One frame pixel for each device pixel, or a stated reason why not.
    private func density() async throws {
        try await load("/")
        let backing = host.window.backingScaleFactor
        guard let page = host.page.live.shown else { throw LiveFault("no page") }
        let wanted = NSSize(width: host.page.bounds.width * backing, height: host.page.bounds.height * backing)
        try require(CGFloat(page.view.tenths) == backing * 10 && page.frames.contains(wanted),
                    "frames \(page.frames) for \(host.page.bounds.size) at \(backing)")
        try require(host.page.live.detail == nil && host.toolbar.destination.isHidden, "false notice")
        print("Drew \(Int(wanted.width)) x \(Int(wanted.height)) frame pixels at \(backing) for each point")
        // The page is shorter than the window. Its background is not.
        try require(page.view.css(page.height) < host.page.bounds.height, "the page is not short")
        let image = try drawn(), right = image.pixelsWide - 12, low = image.pixelsHigh - 2
        let corners = [(1, 1), (right, 1), (1, low), (right, low)].map { color(image, $0.0, $0.1) }
        try require(corners.allSatisfy { $0 == [0xf3, 0xf1, 0xea] }, "paper \(corners)")
        guard backing > 1 else { print("This display cannot show the lower density cases"); return }
        // Too costly at full density. The page still opens and says so.
        try await load("/costly", title: "Costly")
        try require(host.page.live.detail == "Lower detail for this page", "silent loss of detail")
        try require(!host.toolbar.destination.isHidden, "hidden notice")
        try capture("live-lower-detail")
        host.window.appearance = nil
        try await load("/")
        try require(host.page.live.detail == nil, "the next page inherited it")
        // Wider than one frame at this density.
        host.window.setContentSize(NSSize(width: 1500, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try await Self.settled()
        guard let wide = host.page.live.shown else { throw LiveFault("no wide page") }
        try require(wide.view.tenths < wide.view.wanted && host.page.live.detail == "Lower detail at this size", "wide view")
        try require(wide.frames.allSatisfy { $0.width <= 2048 && $0.height <= 2048 }, "a larger frame")
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try await Self.settled()
    }

    private func bundledPages() async throws {
        try await load("/")
        let before = try pixels(), opens = hub.opened.count
        // The bundled reader still refuses all it refused, over this page.
        for address in ["http://fixture.test/", "file:///etc/hosts", "https://127.0.0.1/", "https://router.local/",
                        "javascript:void(0)", "see router.local now"] {
            submit(address)
            try require(try frame.error != nil && frame.url == Self.site + "/", "accepted " + address)
            try require(issue != nil && host.location.stringValue == Self.site + "/", "refusal hidden")
        }
        try require(hub.opened.count == opens, "a refused address reached the broker")
        host.page.send("scroll", 1)
        host.stopPage()
        submit("guide.html")
        try require(try frame.url == Self.site + "/" && frame.pending == "fixture://reader/guide.html", "left early")
        await host.page.settle()
        try require(try frame.url == "fixture://reader/guide.html" && frame.error == nil, "bundled page")
        try require(try !frame.scene.runs.isEmpty && pixels() != before, "live pixels remained")
        try await Self.settled()
        // Home is already loaded under the live page, so it opens at once.
        try await load("/")
        host.goHome()
        await host.page.settle()
        try require(try frame.url == "fixture://reader/index.html", "home")
        try await Self.settled()
    }

    private func tabs() async throws {
        host.newDocument()
        let first = host.page
        submit(Self.site + "/hold")
        host.newDocument()
        try require(loading == nil, "another tab's load shown")
        try await load0()
        host.previousTab()
        try require(host.page === first && loading == "Loading https://fixture.test/hold", "tab state")
        host.stopPage()
        try await Self.settled()
        host.nextTab()
        try require(try frame.url == Self.site + "/", "stop reached a sibling")
    }

    /// Like `load`, while another tab still holds a broker child.
    private func load0() async throws {
        submit(Self.site + "/")
        try await until("load beside a held tab") { try frame.pending == nil && frame.title == Self.title }
        try require(!hub.idle, "the held tab ended")
    }

    /// This child is a probe. It must be refused two files, one connection
    /// and one listener before it may answer, so a page proves all of them.
    func probed() async throws {
        try await load("/color.html", title: "The color of a pixel")
        host.window.close()
        try await Self.settled()
        print("The broker child's place refused both files, a connection and a listener")
    }
}

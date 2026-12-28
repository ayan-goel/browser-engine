import AppKit

enum TabRecovery {
    private typealias Failure = ReaderChecks.Failure
    private static let home = "fixture://reader/index.html"
    private static let guide = "fixture://reader/guide.html"

    static func run(_ primary: TabLauncher, seen: inout Set<Int32>) throws {
        let (host, page, reload, fullHeight) = DispatchQueue.main.sync {
            let host = ReaderWindow()
            // Keep the page at the raster's 1024 points, beside the rail.
            host.window.setContentSize(NSSize(width: 1024 + TabRail.width, height: 640))
            host.window.contentView?.layoutSubtreeIfNeeded()
            return (host, host.page, TabReload(), host.page.bounds.height)
        }
        defer { DispatchQueue.main.sync { host.window.close() } }
        // Back and Forward must both survive. Traverse the actual stacks
        // afterward so unchanged toolbar flags alone cannot pass this case.
        try visit(page, TabReload.color) { page.open("color.html") }
        try visit(page, guide) { page.open("guide.html") }
        try visit(page, TabReload.color) { host.goBack() }
        DispatchQueue.main.sync { page.studyReload = reload }
        primary.expectRefusal(.reload)
        let late = try stopped(primary, host, page, seen: &seen)
        let initial = try replace(.initial, primary, host, page, seen: &seen)
        primary.expectRefusal(.initial)
        let first = try DispatchQueue.main.sync {
            let generation = try page.snapshot().generation
            let image = reload.image
            require(try !page.finishReload(late.job, pixels: late.pixels), "stopped success won")
            let current = try page.snapshot()
            require(current.generation == generation && reload.image === image, "stale frame published")
            return try RetainedScene(page, reload, fullHeight: fullHeight)
        }
        let failed = try replace(.loadingExit, primary, host, page, seen: &seen)
        primary.expectRefusal(.loadingExit)
        try DispatchQueue.main.sync {
            try first.verify(host, page, reload, error: "Page loading failed.")
        }

        let idle = try replace(.reload, primary, host, page, seen: &seen)
        primary.expectRefusal(.replacement)
        let second = try DispatchQueue.main.sync {
            try first.verify(host, page, reload, error: nil)
            let before = try RetainedScene(page, reload, fullHeight: fullHeight)
            host.newTab()
            return before
        }
        let sibling = DispatchQueue.main.sync { host.page }
        primary.loseIdleOwner()
        try DispatchQueue.main.sync {
            require(try reload.interrupted(idle, page: page), "idle owner lost its tab")
        }
        try visit(sibling, guide) {
            // Realize the shorter loading viewport even when delivery is
            // fast. Its pending expansion must never move the returning tab.
            sibling.open("guide.html")
            host.window.contentView?.layoutSubtreeIfNeeded()
        }
        try DispatchQueue.main.sync {
            try checkSibling(host, sibling)
            try second.verify(host, page, reload, error: "Page rendering stopped. Reload to try again.")
        }

        // Only the final explicit Reload can cold-start the spare. Include
        // its handshake, complete receipt and delivery in this one deadline.
        let recovered = try replace(.replacement, nil, host, page, seen: &seen)
        try DispatchQueue.main.sync {
            try second.verify(host, page, reload, error: nil)
            let generation = try page.snapshot().generation
            for job in [initial, failed, idle, recovered] {
                require(try !page.finishReload(job, pixels: nil), "late delivery changed tab")
            }
            require(try !reload.interrupted(idle, page: page), "old interruption won")
            require(try page.snapshot().generation == generation, "obsolete event published")
        }
        try visit(page, guide) { host.goForward() }
        try visit(page, TabReload.color) { host.goBack() }
        try visit(page, home) { host.goBack() }
        require(try DispatchQueue.main.sync { try !page.snapshot().canBack }, "reload added history")
        print("tab-recovery-passed")
    }

    @MainActor private static func begin(_ host: ReaderWindow, _ page: ReaderPage) throws -> ReaderJobHandle {
        guard host.page === page, page.studyReload?.pending == nil else { throw Failure("Retry") }
        host.refresh()
        guard let job = page.studyReload?.pending, try page.snapshot().pending == TabReload.color else {
            throw Failure("Missing reload")
        }
        return job
    }

    private static func stopped(_ launcher: TabLauncher, _ host: ReaderWindow, _ page: ReaderPage,
                                seen: inout Set<Int32>) throws -> (job: ReaderJobHandle, pixels: Data) {
        let deadline = Series.now + 5_000_000_000
        let job = try DispatchQueue.main.sync { try begin(host, page) }
        guard let pixels = try launcher.raster(.stopped, until: deadline, seen: &seen, during: {}) else {
            throw Failure("Missing delayed frame")
        }
        // Hold a complete, valid result across Stop and a newer commit.
        // The two signed frames have identical pixels but different tickets.
        reader_prepare(job.pointer)
        try DispatchQueue.main.sync {
            page.stopLoading()
            require(try page.snapshot().pending == nil, "stop failed")
        }
        require(Series.now < deadline, "late stopped frame")
        return (job, pixels)
    }

    private static func replace(_ row: TabRaster, _ primary: TabLauncher?, _ host: ReaderWindow,
                                _ page: ReaderPage, seen: inout Set<Int32>) throws -> ReaderJobHandle {
        let deadline = Series.now + 5_000_000_000
        let job = try DispatchQueue.main.sync { try begin(host, page) }
        let launcher = try primary ?? TabLauncher.replacement(until: deadline, seen: &seen)
        defer { if primary == nil { launcher.connection.invalidate() } }
        var sibling: ReaderPage?
        let pixels = try launcher.raster(row, until: deadline, seen: &seen) {
            if row == .loadingExit {
                let other = DispatchQueue.main.sync {
                    host.newTab()
                    return host.page
                }
                try visit(other, guide) { other.open("guide.html") }
                sibling = other
            }
        }
        // Only trusted fixture metadata is prepared in process. Exit before
        // output leaves this very job unprepared for Rust's failure path.
        if pixels != nil { reader_prepare(job.pointer) }
        try DispatchQueue.main.sync {
            require(try page.snapshot().pending == TabReload.color, "premature commit")
            // Force the smaller loading viewport before delivery so the
            // recovery check cannot accidentally rely on AppKit coalescing it.
            if row == .initial { host.window.contentView?.layoutSubtreeIfNeeded() }
            require(try page.finishReload(job, pixels: pixels), "reload refused")
            if let sibling { try checkSibling(host, sibling) }
        }
        require(Series.now < deadline, "late tab recovery")
        if row == .replacement { launcher.expectRefusal(.replacement) }
        return job
    }

    @MainActor private static func checkSibling(_ host: ReaderWindow, _ sibling: ReaderPage) throws {
        require(host.page === sibling && host.window.firstResponder === sibling &&
                host.visibleIssue == nil && host.location.stringValue == guide, "sibling disturbed")
        sibling.send("next")
        require(try sibling.snapshot().focus != nil, "sibling input lost")
        host.closeTab()
    }

    private static func visit(_ page: ReaderPage, _ url: String, _ start: @MainActor () -> Void) throws {
        let done = try DispatchQueue.main.sync {
            let previous = page.lastDelivery
            start()
            guard let delivery = page.lastDelivery, delivery !== previous else { throw Failure("No job") }
            return delivery
        }
        require(done.wait(timeout: .now() + 5) == .success, "stalled fixture")
        try DispatchQueue.main.sync {
            let frame = try page.snapshot()
            require(frame.url == url && frame.error == nil && frame.pending == nil, "wrong history")
        }
    }
}

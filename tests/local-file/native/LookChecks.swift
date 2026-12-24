import AppKit

/// Trusted rows in both appearances and both widths, with pictures to review.
extension LocalFileChecks {
    /// Only text that a person could see counts as a stated reason.
    func visibleReason() -> String? {
        files.window?.window.contentView?.layoutSubtreeIfNeeded()
        return files.window?.notice.visibleIssue
    }

    func appearance() async throws {
        try await open("""
            <style>body { margin:40px 56px; font-size:18px } h1 { font-size:34px }
            button { background:#163933; color:#f5f2e8; padding:8px 14px } #done { color:#835031 }</style>
            <h1>Trail notes</h1><p>Three things to check before the pass.</p>
            <p>1. Water at the second bridge</p><p>2. Weather after two</p><p>3. Last bus at 18:40</p>
            <p><button id=add>Mark one done</button></p><p id=done>None done yet.</p><script>
            const out = document.getElementById('done'); let n = 0;
            document.getElementById('add').addEventListener('click', () => {
                if (++n > 2) for (;;) {}
                out.textContent = n + ' of 3 done.';
            });</script>
            """, name: "trail-notes.html")
        try await live()
        guard let window = files.window, let run = window.run else { throw CheckFailure("no page") }
        try require(window.header.mode.stringValue == "Local file, scripts on, offline", "status")
        try require(visibleReason() == nil, "notice on a running page")
        let button = try await press("Mark one done", run)
        try capture("local-running", dark: false, width: 820)
        try capture("local-running-dark", dark: true, width: 820)
        try capture("local-compact", dark: false, width: 480)
        try capture("local-compact-dark", dark: true, width: 440)
        // Restore the size and wait for its frame before using the button.
        window.window.setContentSize(NSSize(width: 820, height: 781))
        try await until("wide frame") { run.frame?.view.width == run.frame.map { 820 * $0.view.scale } }
        try click(button.x, button.y)
        try await until("second click") { run.state == .live }
        try click(button.x, button.y)
        try await settle("limit") { if case .failed = $0 { return true } else { return false } }
        try require(visibleReason() == "A script on the page ran for too long.", "reason")
        try require(window.header.mode.stringValue == "Local file, scripts off, offline", "stopped status")
        try capture("local-stopped", dark: false, width: 820)
        try capture("local-stopped-dark", dark: true, width: 820)
    }

    /// Find the page's button by the change it makes.
    private func press(_ name: String, _ run: LocalRun) async throws -> NSPoint {
        let first = run.frame?.pixels
        for y in stride(from: 250.0, to: 460, by: 12) {
            try click(90, y)
            try await Task.sleep(nanoseconds: 80_000_000)
            if run.frame?.pixels != first { return NSPoint(x: 90, y: y) }
        }
        throw CheckFailure("no button " + name)
    }

    private func capture(_ name: String, dark: Bool, width: CGFloat) throws {
        guard let window = files.window else { throw CheckFailure("no window") }
        window.window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
        window.window.setContentSize(NSSize(width: width, height: 781))
        guard let frame = window.window.contentView?.superview else { throw CheckFailure("no frame") }
        frame.layoutSubtreeIfNeeded()
        let header = window.header
        // INVARIANT: the origin, status and action never overlap or leave the
        // window, and the page starts below them.
        let parts = [header.origin, header.mode, header.stop.isHidden ? header.again : header.stop]
            .map { header.convert($0.bounds, from: $0) }
        for (index, part) in parts.enumerated() {
            try require(header.bounds.contains(part) && part.width > 40, "\(name) clips a trusted part")
            for other in parts[(index + 1)...] {
                try require(!part.intersects(other), "\(name) overlaps trusted parts")
            }
        }
        try require(window.surface.frame.maxY <= header.frame.minY + 0.5 || window.surface.frame.minY >= header.frame.maxY - 0.5,
                    "\(name) page covers the header")
        try require(!window.window.isVisible, "test window appeared")
        guard let image = frame.bitmapImageRepForCachingDisplay(in: frame.bounds) else { throw CheckFailure("surface") }
        frame.cacheDisplay(in: frame.bounds, to: image)
        guard let png = image.representation(using: .png, properties: [:]) else { throw CheckFailure("png") }
        print("capture \(name) \(png.base64EncodedString())")
    }
}

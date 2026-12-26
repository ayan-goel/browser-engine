import AppKit

@MainActor
enum ReaderChecks {
    struct Failure: Error, CustomStringConvertible {
        let description: String
        #if HOST_PROBE
        // This host exercises private records. Only the compiler's source
        // location can cross the diagnostic pipe, never the runtime reason.
        init(_ reason: String, file: StaticString = #fileID, line: UInt = #line) {
            let name = String(describing: file).split(separator: "/").last ?? ""
            description = "Fixture check \(name):\(line)"
        }
        #else
        init(_ reason: String) { description = reason }
        #endif
    }

    static func run(_ reader: ReaderWindow) async throws {
        let page = reader.page
        let window = reader.window
        guard let root = window.contentView else { throw Failure("Missing content view") }
        root.layoutSubtreeIfNeeded()
        let start = try page.snapshot()
        guard start.error == nil, !start.canBack, reader.back.isEnabled == false,
              !start.scene.runs.isEmpty, start.scene.links.count >= 1 else {
            throw Failure("Initial fixture or navigation controls are invalid")
        }

        try checkPaint(page)
        try capture(root, back: reader.back)
        for _ in 0..<10 { page.send("zoom-in") }
        let zoomed = try page.snapshot()
        guard zoomed.zoom == 2, zoomed.scene.height > start.scene.height else {
            throw Failure("Zoom did not reflow the reader")
        }
        page.send("next")
        let focusedZoom = try page.snapshot()
        guard let target = focusedZoom.scene.runs.first(where: { $0.link == 0 }) else {
            throw Failure("Missing link after zoom")
        }
        let rect = focusedZoom.viewRect(target.bounds)
        page.send("click", rect.midX, rect.midY)
        await page.settle()
        guard try page.snapshot().title == "Where the line breaks" else {
            throw Failure("Zoomed pointer did not reach the first link")
        }
        page.send("back")
        await page.settle()
        page.send("zoom-reset")
        page.send("scroll", -start.scene.height)
        guard try page.snapshot().scene.height == start.scene.height else {
            throw Failure("Reset did not recover original geometry")
        }

        // Exercise a real width change so stale geometry cannot pass the input checks.
        window.setContentSize(NSSize(width: 490, height: 420))
        root.layoutSubtreeIfNeeded()
        let narrow = try page.snapshot()
        guard narrow.scene.height > start.scene.height else { throw Failure("No reflow") }

        try key(page, code: 125, characters: "\u{f701}")
        guard try page.snapshot().scroll > 0 else { throw Failure("Arrow key did not scroll") }
        try key(page, code: 48, characters: "\t")
        let focused = try page.snapshot()
        guard focused.focus == 0 else { throw Failure("Tab did not focus the first link") }

        try key(page, code: 36, characters: "\r")
        await page.settle()
        let second = try page.snapshot()
        guard second.error == nil, second.url != start.url, reader.back.isEnabled else {
            throw Failure("Keyboard navigation did not commit the second page")
        }
        reader.back.performClick(nil)
        await page.settle()
        let restored = try page.snapshot()
        guard restored.url == start.url, restored.scroll == focused.scroll,
              reader.forward.isEnabled else { throw Failure("Back did not restore the page") }

        guard let run = restored.scene.runs.first(where: {
            $0.link == 0 && $0.width > 0 && $0.y >= restored.scroll
                && $0.y + $0.height <= restored.scroll + page.bounds.height
        }) else { throw Failure("First link outside viewport") }

        let point = NSPoint(x: run.x + run.width / 2, y: run.y + run.height / 2 - restored.scroll)
        guard let click = NSEvent.mouseEvent(
            with: .leftMouseDown, location: page.convert(point, to: nil), modifierFlags: [],
            timestamp: 0, windowNumber: window.windowNumber, context: nil, eventNumber: 1,
            clickCount: 1, pressure: 1
        ) else { throw Failure("Unable to create click event") }
        page.mouseDown(with: click)
        await page.settle()
        guard try page.snapshot().url == second.url else { throw Failure("Pointer hit test failed") }
        try key(page, code: 48, characters: "\t")
        try key(page, code: 36, characters: "\r")
        await page.settle()
        let fragment = try page.snapshot()
        guard fragment.url == start.url + "#navigation", fragment.scroll > 0,
              fragment.error == nil else { throw Failure("Fragment link failed") }
        reader.back.performClick(nil)
        await page.settle()
        reader.forward.performClick(nil)
        await page.settle()
        guard try page.snapshot().url == fragment.url else { throw Failure("Forward failed") }
        let viewport = page.bounds.height
        for _ in 0..<2 {
            try key(page, code: 48, characters: "\u{19}", modifiers: .shift)
        }
        let beforeError = try page.snapshot()
        guard beforeError.focus == fragment.scene.links.count - 2 else {
            throw Failure("Reverse focus did not reach the missing link")
        }
        try key(page, code: 36, characters: "\r")
        await page.settle()
        root.layoutSubtreeIfNeeded()
        let failed = try page.snapshot()
        guard let message = failed.error, reader.visibleIssue == message,
              failed.scroll == beforeError.scroll, failed.url == beforeError.url,
              page.bounds.height < viewport else {
            throw Failure("Missing page did not retain position and show its error")
        }

        reader.back.performClick(nil)
        await page.settle()
        root.layoutSubtreeIfNeeded()
        guard reader.visibleIssue == nil, page.bounds.height == viewport,
              try page.snapshot().url == second.url else {
            throw Failure("Recovering from a missing page did not restore the viewport")
        }
        let address = try page.snapshot().url
        page.open("index.html\0outside")
        let rejected = try page.snapshot()
        guard rejected.error != nil, rejected.url == address else {
            throw Failure("Invalid address opened its truncated prefix")
        }
        page.open("index.html")
        await page.settle()
        let home = try page.snapshot()
        guard home.error == nil, home.url == start.url else {
            throw Failure("Typed local reference failed")
        }
        window.setContentSize(NSSize(width: 820, height: 810))
        root.layoutSubtreeIfNeeded()
        page.open("color.html")
        await page.settle()
        guard try page.snapshot().title == "The color of a pixel" else {
            throw Failure("The styled document did not commit")
        }
        try checkColor(page)
        page.send("back")
        await page.settle()
        print("Reader checks passed. Captured target/reader.png")
    }

    private static func checkColor(_ page: ReaderPage) throws {
        guard let image = page.bitmapImageRepForCachingDisplay(in: page.bounds) else {
            throw Failure("Missing styled viewport")
        }
        page.cacheDisplay(in: page.bounds, to: image)
        let scale = CGFloat(image.pixelsWide) / page.bounds.width
        // colorAt can return generic calibrated RGB even for a Display P3
        // bitmap. Convert the tagged pixel through Core Graphics before
        // allowing two levels of round-trip quantization per channel.
        let sample = CGRect(x: floor(80 * scale), y: floor(40 * scale), width: 1, height: 1)
        guard let pixel = image.cgImage?.cropping(to: sample),
              let space = CGColorSpace(name: CGColorSpace.sRGB),
              let context = CGContext(data: nil, width: 1, height: 1, bitsPerComponent: 8,
                                      bytesPerRow: 4, space: space,
                                      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
              let rgba = context.data?.assumingMemoryBound(to: UInt8.self) else {
            throw Failure("Could not transform the sampled color")
        }
        context.draw(pixel, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        guard abs(Int(rgba[0]) - 23) <= 2, abs(Int(rgba[1]) - 78) <= 2,
              abs(Int(rgba[2]) - 86) <= 2, rgba[3] == 255 else {
            throw Failure("CSS header mismatch: \(rgba[0]), \(rgba[1]), \(rgba[2])")
        }
        guard let png = image.representation(using: .png, properties: [:]) else {
            throw Failure("Unable to encode styled viewport")
        }
        try png.write(to: URL(fileURLWithPath: "target/color.png"), options: .atomic)
    }

    private static func key(
        _ page: ReaderPage, code: UInt16, characters: String, modifiers: NSEvent.ModifierFlags = []
    ) throws {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: modifiers, timestamp: 0,
            windowNumber: page.window?.windowNumber ?? 0, context: nil, characters: characters,
            charactersIgnoringModifiers: characters, isARepeat: false, keyCode: code
        ) else { throw Failure("Unable to create key event") }
        page.keyDown(with: event)
    }

    private static func checkPaint(_ page: ReaderPage) throws {
        // Inspect the reader alone so toolbar controls cannot mask a blank document.
        // Use a relative sample instead of a fixed color to support both appearances.
        guard let bitmap = page.bitmapImageRepForCachingDisplay(in: page.bounds) else {
            throw Failure("Unable to allocate a page bitmap")
        }
        page.cacheDisplay(in: page.bounds, to: bitmap)
        let background = bitmap.colorAt(x: 0, y: 0)
        for y in stride(from: 0, to: bitmap.pixelsHigh, by: 3) {
            for x in stride(from: 0, to: bitmap.pixelsWide - 32, by: 3) {
                if bitmap.colorAt(x: x, y: y) != background { return }
            }
        }
        throw Failure("The page surface is blank")
    }

    private static func capture(_ view: NSView, back: NSButton) throws {
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else {
            throw Failure("Unable to allocate the reader surface")
        }
        view.cacheDisplay(in: view.bounds, to: image)
        let button = back.convert(back.bounds, to: view)
        guard !button.isEmpty, view.bounds.contains(button), !back.isHiddenOrHasHiddenAncestor else {
            throw Failure("Back button is missing from the toolbar: \(button)")
        }
        guard button.width < 2 * button.height else {
            throw Failure("Back button stretched into the address area: \(button)")
        }
        let scale = Double(image.pixelsWide) / view.bounds.width
        let top = Int((view.bounds.maxY - button.maxY) * scale)
        let bottom = Int((view.bounds.maxY - button.minY) * scale)
        // A visible page can overpaint the toolbar even with valid constraints.
        // Inspect the composited button region, not a separate control bitmap.
        let background = image.colorAt(x: 1, y: top)
        guard background?.alphaComponent == 1 else {
            throw Failure("Toolbar has a transparent background")
        }
        let visible = (top..<bottom).contains { y in
            (Int(button.minX * scale)..<Int(button.maxX * scale)).contains { x in
                image.colorAt(x: x, y: y) != background
            }
        }
        guard visible else { throw Failure("Toolbar has no ink in Back region \(button)") }
        guard let png = image.representation(using: .png, properties: [:]) else {
            throw Failure("Unable to encode the reader surface")
        }
        try png.write(to: URL(fileURLWithPath: "target/reader.png"), options: .atomic)
    }
}

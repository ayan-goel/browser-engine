import AppKit

/// Compact, private and long-address states with their real owners.
@MainActor
enum WindowStateChecks {
    typealias Failure = ReaderChecks.Failure

    static func run() async throws {
        try checkContrast()
        try await checkPrivate()
        try await checkLongAddress()
        print("Compact and private window checks passed.")
    }

    private static func settle(_ host: ReaderWindow, _ width: CGFloat, _ height: CGFloat) {
        host.window.setContentSize(NSSize(width: width, height: height))
        host.window.contentView?.layoutSubtreeIfNeeded()
    }

    private static func checkPrivate() async throws {
        let host = ReaderWindow(privateMode: true)
        defer { host.window.close() }
        guard let root = host.window.contentView else { throw Failure("Missing content view") }
        host.page.open(LibraryChecks.color)
        await host.page.settle()
        for _ in 0..<3 { host.newTab() }
        host.selectRelative(1)
        let barred = [#selector(host.showLibrary), #selector(host.showHistory), #selector(host.showSavedTabs),
                      #selector(host.bookmarkPage), #selector(host.reopenTab)]
        for (width, height, name) in [(1052, 781, "private"), (440, 744, "private-compact"), (440, 300, "private-minimum")] {
            settle(host, CGFloat(width), CGFloat(height))
            let buttons = root.descendants.compactMap { $0 as? NSButton }
            guard !buttons.contains(where: { barred.contains($0.action ?? #selector(NSObject.description)) }),
                  !host.moreMenu().items.contains(where: { $0.title.contains("Library") || $0.title.contains("Bookmark") }),
                  barred.allSatisfy({ !host.validateMenuItem(NSMenuItem(title: "", action: $0, keyEquivalent: "")) }) else {
                throw Failure("Private window offered a saved record")
            }
            // The tab column names a private window. Without it the first row does.
            let label = host.compactChrome ? host.toolbar.mode : host.rail.heading
            let shown = label.convert(label.bounds, to: root)
            let address = host.toolbar.address
            guard label.stringValue == "Private", !label.isHiddenOrHasHiddenAncestor, root.bounds.contains(shown),
                  label.bounds.width >= label.intrinsicContentSize.width,
                  !label.bounds.intersects(address.convert(address.bounds, to: label)),
                  host.rail.rows.allSatisfy({ $0.sketch == nil }), host.miniatures.painted == 0 else {
                throw Failure("Private status is clipped or a private page was pictured at \(width) points")
            }
            for dark in [false, true] {
                try ChromeCapture.save(host, name, width: CGFloat(width), height: CGFloat(height), dark: dark)
            }
        }
    }

    private static func checkLongAddress() async throws {
        let records = try await ChromeCapture.Records()
        defer { records.remove() }
        let host = ReaderWindow(library: records.store)
        defer { host.window.close() }
        let long = LibraryChecks.guide + "#" + String(repeating: "where-the-line-breaks-", count: 12)
        host.page.open(LibraryChecks.guide)
        await host.page.settle()
        host.page.open(long)
        await host.page.settle()
        for (width, height, name) in [(1052, 781, "address"), (440, 744, "address-compact")] {
            settle(host, CGFloat(width), CGFloat(height))
            guard host.location.stringValue == long else { throw Failure("Long address lost text") }
            try await ChromeCapture.pictures(host)
            // The origin must fit even when the rest of the address does not.
            let origin = String(AddressPlate.origin(long)).width(Face.text())
            guard origin + 12 < host.location.bounds.width, host.location.bounds.width >= 145 else {
                throw Failure("Address hides where the page comes from")
            }
            try ChromeCapture.save(host, name, width: CGFloat(width), height: CGFloat(height))
            host.editAddress()
            guard let editor = host.location.currentEditor(), editor.string == long,
                  editor.selectedRange.length == long.utf16.count, host.toolbar.address.focused else {
                throw Failure("Editing did not expose the whole address")
            }
            for dark in [false, true] {
                try ChromeCapture.save(host, name + "-edit", width: CGFloat(width), height: CGFloat(height), dark: dark)
            }
            host.cancelEditing()
            guard !host.toolbar.address.focused, host.location.stringValue == long else {
                throw Failure("Escape left the address in editing style")
            }
        }
    }

    /// Text needs 4.5:1 and a control edge 3:1 against its own surface.
    private static func checkContrast() throws {
        let text: [(String, NSColor, NSColor)] = [
            ("text", Tone.text, Tone.bar), ("detail", Tone.detail, Tone.bar), ("tab", Tone.railDetail, Tone.rail),
            ("tab detail", Tone.detail, Tone.rail), ("match", Tone.detail, Tone.hover), ("signal", Tone.signal, Tone.bar),
            ("current match", Tone.onMark, Tone.mark), ("failure", Tone.onInverse, Tone.inverse), ("failed address", Tone.inverseDetail, Tone.inverse)
        ]
        // A private window uses the dark values on its own darker surfaces.
        let hidden: [(String, NSColor, NSColor)] = [
            ("private text", Tone.text, Tone.privateBar), ("private detail", Tone.detail, Tone.privateRail),
            ("private tab", Tone.railDetail, Tone.privateRail), ("private address", Tone.detail, Tone.privateBar)
        ]
        for name in [NSAppearance.Name.aqua, .darkAqua, .accessibilityHighContrastAqua, .accessibilityHighContrastDarkAqua] {
            guard let appearance = NSAppearance(named: name) else { continue }
            var failure: String?
            appearance.performAsCurrentDrawingAppearance {
                let dark = name == .darkAqua || name == .accessibilityHighContrastDarkAqua
                for (label, front, back) in text + (dark ? hidden : []) where ratio(front, back) < 4.5 { failure = label }
                for back in [Tone.bar, Tone.rail] where ratio(Tone.text, back) < 3 || ratio(Tone.signal, back) < 3 { failure = "focus" }
                if ratio(Tone.line, Tone.bar) < 3 { failure = "field edge" }
            }
            if let failure { throw Failure("Low contrast for \(failure) in \(name.rawValue)") }
        }
    }

    private static func ratio(_ a: NSColor, _ b: NSColor) -> CGFloat {
        func light(_ color: NSColor) -> CGFloat {
            guard let rgb = color.usingColorSpace(.sRGB) else { return 0 }
            let parts = [rgb.redComponent, rgb.greenComponent, rgb.blueComponent]
                .map { $0 <= 0.04045 ? $0 / 12.92 : pow(($0 + 0.055) / 1.055, 2.4) }
            return 0.2126 * parts[0] + 0.7152 * parts[1] + 0.0722 * parts[2]
        }
        let (x, y) = (light(a), light(b))
        return (max(x, y) + 0.05) / (min(x, y) + 0.05)
    }
}

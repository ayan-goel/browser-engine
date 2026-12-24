import AppKit

/// Read the tree that VoiceOver receives, without turning VoiceOver on.
@MainActor
enum AccessibilityChecks {
    typealias Failure = ReaderChecks.Failure

    static func run(_ host: ReaderWindow) async throws {
        host.window.setContentSize(NSSize(width: 1052, height: 781))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try checkChrome(host, ["New Tab", "Tab, Reading the web", "Close Tab", "Offline", "Back", "Forward",
                               "Reload", "Home", "Document address", "More", "Document", "FIELD NOTES / 01"])
        // At this width the first link needs at least two lines.
        host.window.setContentSize(NSSize(width: 440, height: 520))
        host.window.contentView?.layoutSubtreeIfNeeded()
        try checkChrome(host, ["Show Tabs, 1 open", "Offline", "New Tab", "Back", "Forward", "Reload",
                               "Document address", "More", "Document", "FIELD NOTES / 01"])
        try checkReadingOrder(host.page, host.text)
        try await checkWrappedLinks(host)
        print("Accessibility order passed.")
    }

    /// Depth-first order of the elements an assistive client can reach.
    static func labels(_ element: Any, into found: inout [String]) {
        guard let item = element as? NSAccessibilityProtocol else { return }
        if item.isAccessibilityElement() {
            // Static text has no label. An assistive client reads its value.
            let label = item.accessibilityLabel() ?? ""
            let spoken = label.isEmpty && item.accessibilityRole() == .staticText
                ? item.accessibilityValue() as? String ?? "" : label
            if !spoken.isEmpty { found.append(spoken) }
        }
        for child in NSAccessibility.unignoredChildren(from: item.accessibilityChildren() ?? []) {
            labels(child, into: &found)
        }
    }

    private static func checkChrome(_ host: ReaderWindow, _ expected: [String]) throws {
        guard let root = host.window.contentView else { throw Failure("Missing content view") }
        var found: [String] = []
        labels(root, into: &found)
        // Compare positions, so a control AppKit adds between two of ours
        // does not matter but a missing or reordered control does.
        var start = 0
        for label in expected {
            guard let next = found[start...].firstIndex(of: label) else {
                throw Failure("\(label) is missing or out of order in \(found.prefix(24))")
            }
            start = next + 1
        }
    }

    private static func checkReadingOrder(_ page: ReaderPage, _ text: ReaderText) throws {
        text.selectDocument()
        guard let nodes = page.accessibilityChildren() as? [NSAccessibilityElement],
              let content = text.selectedText else { throw Failure("Missing document text") }
        text.clear()
        // Adjacent runs such as "world" and "." have no space between them.
        // Compare every other character in order.
        func letters(_ string: String) -> String { string.filter { !$0.isWhitespace } }
        let spoken = nodes.compactMap { $0.accessibilityLabel() }.joined()
        guard !spoken.isEmpty, letters(spoken) == letters(content) else { throw Failure("Spoken text differs from the page") }
        for node in nodes where node.accessibilityParent() as? ReaderPage !== page {
            throw Failure("Document text has the wrong parent")
        }
    }

    private static func checkWrappedLinks(_ host: ReaderWindow) async throws {
        let page = host.page
        let frame = try page.snapshot()
        func nodes() -> [NSAccessibilityElement] {
            (page.accessibilityChildren() as? [NSAccessibilityElement] ?? [])
                .filter { $0.accessibilityRole() == .link }
        }
        let links = nodes()
        let pieces = frame.scene.links.indices.map { link in
            frame.scene.runs.filter { $0.link == link }
        }
        // One stop per link, however many lines its text needs.
        guard links.count == frame.scene.links.count, Set(pieces[0].map(\.y)).count > 1 else {
            throw Failure("Expected one element for each link and a wrapped first link")
        }
        for (link, runs) in zip(links, pieces) {
            guard link.accessibilityLabel() == runs.map(\.text).joined(separator: " ") else {
                throw Failure("A wrapped link lost part of its text")
            }
        }
        let lines = pieces[0].map { frame.viewRect($0.bounds).height }
        guard links[0].accessibilityFrame().height > lines[0] * 1.5 else {
            throw Failure("A wrapped link reports only one line")
        }
        guard links[0].accessibilityPerformPress() else { throw Failure("Wrapped link refused a press") }
        await page.settle()
        guard try page.snapshot().url == LibraryChecks.guide, !links[0].accessibilityPerformPress() else {
            throw Failure("Wrapped link missed its page or stayed active")
        }
        host.goBack()
        await page.settle()
        guard nodes().count == links.count else { throw Failure("Back did not restore the links") }
    }
}

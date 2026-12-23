import AppKit

// An offscreen design study. Only the sidebar toggle and the ordinary
// reader are live. All other controls show fixed local states.
@MainActor
final class StudyWindow: Plate {
    let page = ReaderPage(navigation: ReaderQueue())
    let tabs = Plate()
    let library = Plate()
    let issue = Plate()
    private(set) var toggle = NSButton()
    private(set) var address = NSTextField()
    private(set) var status = NSTextField()
    private(set) var ink = Ink(dark: false)
    private var count = 3
    private var privacy = false
    private var error = false
    private var collapsed = false

    func prepare() async throws {
        page.frame = NSRect(x: 224, y: 56, width: 820, height: 725)
        page.clipsToBounds = true
        addSubview(page)
        page.send("resize", 820, 725)
        page.open("color.html")
        guard let delivery = page.lastDelivery else { throw ReaderBridge.Failure.unavailable }
        await withCheckedContinuation { continuation in
            delivery.notify(queue: .main) { continuation.resume() }
        }
        let current = try page.snapshot()
        precondition(current.title == "The color of a pixel" && current.error == nil)
    }

    @objc private func collapse() {
        collapsed.toggle()
        configure(dark: ink.dark, count: count, privateMode: privacy, error: error)
    }

    func configure(dark: Bool, count: Int, privateMode: Bool, error: Bool) {
        self.count = count
        privacy = privateMode
        self.error = error
        ink = Ink(dark: dark)
        fill = ink.bar
        for view in subviews where view !== page { view.removeFromSuperview() }
        for group in [tabs, library, issue] {
            for child in group.subviews { child.removeFromSuperview() }
        }
        let compact = bounds.width < 900 || bounds.height < 480 || collapsed
        let x: CGFloat = compact ? 0 : 224
        let bar: CGFloat = compact ? 96 : 56
        let top = bar + (error ? 73 : 0)
        let width = bounds.width - x
        tabs.frame = NSRect(x: 0, y: 0, width: x, height: bounds.height)
        tabs.isHidden = compact
        library.isHidden = privateMode
        addSubview(tabs)
        if !compact { sidebar(count, privateMode) }
        let header = plate(.init(x: x, y: 0, width: width, height: bar), ink.bar)
        navigation(header, compact: compact)
        toggle = compact
            ? header.symbol("sidebar.left", "Show sidebar", 75, 8, ink.text)
            : tabs.symbol("sidebar.left", "Hide sidebar", 181, 12, ink.railText)
        toggle.target = self
        toggle.action = #selector(collapse)
        // At minimum width toggling cannot leave a 224 pt content column.
        toggle.isEnabled = bounds.width >= 900 && bounds.height >= 480
        toggle.isHidden = !toggle.isEnabled
        issue.frame = .init(x: x, y: bar, width: width, height: error ? 73 : 0)
        issue.isHidden = !error
        addSubview(issue)
        if error { retry() }
        // Never put page pixels behind the committed address or failure strip.
        page.frame = .init(x: x, y: top, width: width, height: bounds.height - top)
    }

    private func navigation(_ header: Plate, compact: Bool) {
        let width = header.bounds.width
        if compact {
            header.lights(16, 18)
            let canExpand = width >= 900 && bounds.height >= 480
            let chip = header.plate(.init(x: canExpand ? 111 : 82, y: 9, width: 88, height: 30), ink.field, 6)
            chip.label(String(count) + " tabs", .init(x: 11, y: 7, width: 55, height: 18), ink.text, 12, .semibold)
            chip.symbol("chevron.down", "All tabs", 57, 0, ink.text, size: 11)
            header.symbol("plus", "New tab", width - 43, 8, ink.text)
        }
        let y: CGFloat = compact ? 56 : 12
        header.symbol("arrow.left", "Back", 12, y, ink.text)
        let forward = header.symbol("arrow.right", "Forward", 46, y, ink.detail)
        forward.isEnabled = false
        header.symbol("arrow.clockwise", "Reload", compact ? width - 80 : 80, y, ink.text)
        if !compact { header.symbol("house", "Home", 114, y, ink.text) }
        header.symbol("ellipsis", "More", width - 44, y, ink.text)
        let start: CGFloat = compact ? 84 : 156
        let end = width - (compact ? 84 : (privacy ? 182 : 137))
        let field = header.plate(.init(x: start, y: y - 1, width: end - start, height: 34), ink.field, 8)
        field.edge = ink.line
        field.symbol("doc.text", "Local document", 3, 1, ink.detail, size: 13)
        // The last committed snapshot is the sole source of the active URL.
        // Even the error sample leaves it untouched.
        let key = (try? page.snapshot().url) ?? ""
        address = field.label(key, .init(x: 34, y: 8, width: field.bounds.width - (privacy ? 42 : 70),
                                         height: 19), ink.detail, 12, .regular, mono: true)
        let text = NSMutableAttributedString(attributedString: address.attributedStringValue)
        let root = "fixture://reader"
        if key.hasPrefix(root) {
            text.addAttributes([.foregroundColor: ink.text, .font: NSFont.monospacedSystemFont(
                ofSize: 12, weight: .semibold)], range: NSRange(location: 0, length: root.utf16.count))
        }
        address.attributedStringValue = text
        address.cell?.usesSingleLineMode = true
        address.lineBreakMode = .byTruncatingTail
        address.setAccessibilityLabel("Committed address")
        if !privacy { field.symbol("bookmark", "Bookmark", field.bounds.width - 34, 1, ink.text, size: 13) }
        let statusX = compact ? width - 176 : end + 4
        let statusY = compact ? 8 : y
        let color = privacy ? (ink.dark ? NSColor.ink(0xebd1a1) : NSColor.ink(0x704121)) : ink.detail
        header.symbol(privacy ? "eyeglasses" : "wifi.slash", "Browsing mode", statusX, statusY, color, size: 13)
        status = header.label(privacy ? "Private · Offline" : "Offline",
                              .init(x: statusX + 29, y: statusY + 8, width: privacy ? 102 : 54, height: 18),
                              color, 12, .medium)
        precondition(status.intrinsicContentSize.width <= status.bounds.width)
        header.plate(.init(x: 0, y: header.bounds.height - 1, width: width, height: 1), ink.line)
    }

    private func retry() {
        let width = issue.bounds.width
        issue.fill = ink.notice
        issue.symbol("exclamationmark.circle", "Error", 10, 20, ink.warning)
        issue.label("The connection failed.", .init(x: 48, y: 15, width: width - 155, height: 20),
                    ink.text, 13, .semibold)
        let failed = issue.label("fixture://reader/guide.html",
            .init(x: 48, y: 39, width: width - 155, height: 20), ink.warning, 12, .regular, mono: true)
        precondition(failed.stringValue != address.stringValue && failed.bounds.width >= failed.intrinsicContentSize.width)
        let action = issue.plate(.init(x: width - 88, y: 20, width: 72, height: 32),
                                 ink.dark ? ink.paper : ink.rail, 6)
        action.label("Retry", .init(x: 0, y: 7, width: 72, height: 19),
                     ink.dark ? ink.rail : ink.paper, 13, .semibold).alignment = .center
    }
}

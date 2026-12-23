import AppKit

// Only the study's chapter picker, tab rail, sidebar toggle and reader are live.
// The rest of the chrome illustrates local states without external effects.
@MainActor
final class StudyWindow: Plate {
    var page = ReaderPage(navigation: ReaderQueue())
    var readers: [ReaderPage] = []
    var tabButtons: [NSButton] = []
    var closeTab: NSButton?
    var newTab = NSButton()
    var closePicker: NSButton?
    var collection: ChapterPicker?
    var loading: ReaderPage?
    var currentChapter = Chapter.color
    let tabs = Plate()
    let library = Plate()
    let issue = Plate()
    private(set) var toggle = NSButton()
    private(set) var address = NSTextField()
    private(set) var status = NSTextField()
    private(set) var ink = Ink(dark: false)
    var count = 3
    var privacy = false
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
        let total = count + (collection == nil ? 0 : 1)
        tabButtons.removeAll()
        closeTab = nil
        closePicker = nil
        if !compact { sidebar(total, privateMode) }
        let header = plate(.init(x: x, y: 0, width: width, height: bar), ink.bar)
        navigation(header, compact: compact)
        newTab.target = self
        newTab.action = #selector(openCollection(_:))
        // Stay within the visible rows of the wide three-reader exercise.
        // Overflow remains a separate layout sample without live buttons.
        newTab.isEnabled = collection == nil && readers.count < 3
        closePicker?.target = self
        closePicker?.action = #selector(closeCollection(_:))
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
        page.isHidden = collection != nil
        if let collection {
            collection.frame = page.frame
            addSubview(collection)
            collection.needsLayout = true
            collection.layoutSubtreeIfNeeded()
        }
    }

    private func navigation(_ header: Plate, compact: Bool) {
        let width = header.bounds.width
        if compact {
            header.lights(16, 18)
            let canExpand = width >= 900 && bounds.height >= 480
            let chip = header.plate(.init(x: canExpand ? 111 : 82, y: 9, width: 88, height: 30), ink.field, 6)
            chip.label(String(count + (collection == nil ? 0 : 1)) + " tabs", .init(x: 11, y: 7, width: 55, height: 18), ink.text, 12, .semibold)
            chip.symbol("chevron.down", "All tabs", 57, 0, ink.text, size: 11)
            if collection == nil {
                newTab = header.symbol("plus", "New tab", width - 43, 8, ink.text)
            } else {
                closePicker = header.symbol("xmark", "Close tab", width - 43, 8, ink.text)
            }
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
        if collection != nil {
            field.edge = ink.dark ? .ink(0x80cbb3) : .ink(0x257262)
            field.symbol("magnifyingglass", "Location", 3, 1, ink.text, size: 13)
            field.plate(.init(x: 36, y: 8, width: 2, height: 18), field.edge!)
            address = field.label("Open a local page",
                                  .init(x: 44, y: 8, width: field.bounds.width - 55, height: 18), ink.detail)
        } else {
            committedLocation(in: field)
        }
        mode(in: header, compact: compact, end: end, y: y)
    }

    private func committedLocation(in field: Plate) {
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
    }

    private func mode(in header: Plate, compact: Bool, end: CGFloat, y: CGFloat) {
        let statusX = compact ? header.bounds.width - 176 : end + 4
        let statusY = compact ? 8 : y
        let color = privacy ? (ink.dark ? NSColor.ink(0xebd1a1) : NSColor.ink(0x704121)) : ink.detail
        header.symbol(privacy ? "eyeglasses" : "wifi.slash", "Browsing mode", statusX, statusY, color, size: 13)
        status = header.label(privacy ? "Private · Offline" : "Offline",
                              .init(x: statusX + 29, y: statusY + 8, width: privacy ? 102 : 54, height: 18),
                              color, 12, .medium)
        precondition(status.intrinsicContentSize.width <= status.bounds.width)
        header.plate(.init(x: 0, y: header.bounds.height - 1, width: header.bounds.width, height: 1), ink.line)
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

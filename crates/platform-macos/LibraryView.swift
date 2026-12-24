import AppKit

final class LibraryList: NSStackView {
    override var isFlipped: Bool { true }
}

final class LibraryView: NSView {
    let sections = SectionTabs(["Bookmarks", "History", "Saved Tabs"])
    let search = ChromeField(string: "")
    let name = ChromeField(string: "")
    private(set) lazy var searchPlate = FieldPlate(search, symbol: "magnifyingglass")
    private(set) lazy var namePlate = FieldPlate(name)
    let status = NSTextField(wrappingLabelWithString: "")
    let optionBar = NSStackView()
    let tools = NSStackView()
    let list = LibraryList()
    private let scroll = NSScrollView()
    private let footer = NSStackView()
    private let done = PlateButton("Done", nil, nil)
    private let header = NSTextField(labelWithString: "Library")

    override func draw(_ dirtyRect: NSRect) {
        Tone.canvas.setFill()
        dirtyRect.fill()
    }

    func connect(_ sheet: LibrarySheet) {
        header.font = Face.title(26)
        header.textColor = Tone.text
        header.setContentHuggingPriority(.defaultLow, for: .horizontal)
        done.target = sheet
        done.action = #selector(sheet.cancel)
        done.keyEquivalent = "\u{1b}"
        sections.target = sheet
        sections.action = #selector(sheet.switchSection)
        search.configure("Search", font: Face.text(), placeholder: "Search")
        search.cell?.setAccessibilitySubrole(.searchField)
        search.target = sheet
        search.action = #selector(sheet.search)
        name.configure("Bookmark name", font: Face.text(), placeholder: "Bookmark name")
        for (field, plate) in [(search, searchPlate), (name, namePlate)] {
            field.delegate = sheet
            field.focusChanged = { [weak plate] focused in plate?.show(focus: focused) }
        }
        status.font = Face.text(12)
        status.textColor = Tone.detail
        list.orientation = .vertical
        list.alignment = .leading
        list.spacing = 4
        list.edgeInsets = NSEdgeInsets(top: 0, left: 0, bottom: 4, right: 0)
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.scrollerStyle = .overlay
        scroll.documentView = list
        list.translatesAutoresizingMaskIntoConstraints = false
        let title = NSStackView(views: [header, NSView(), done])
        let stack = NSStackView(views: [title, sections, tools, optionBar, scroll, status, footer])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 8
        for view in stack.arrangedSubviews {
            view.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
        }
        addSubview(stack)
        stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 24),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -24),
            stack.topAnchor.constraint(equalTo: topAnchor, constant: 16),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -16),
            list.widthAnchor.constraint(equalTo: scroll.contentView.widthAnchor),
            list.topAnchor.constraint(equalTo: scroll.contentView.topAnchor),
            list.leadingAnchor.constraint(equalTo: scroll.contentView.leadingAnchor),
        ])
    }

    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if !sections.isHidden, event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command,
           let key = event.charactersIgnoringModifiers,
           let index = ["1", "2", "3"].firstIndex(of: key) {
            sections.selectedSegment = index
            return sections.sendAction(sections.action, to: sections.target)
        }
        return super.performKeyEquivalent(with: event)
    }

    /// Offer the search field for the sections that have one.
    func offerSearch(_ prompt: String) {
        searchPlate.isHidden = false
        tools.isHidden = false
        search.placeholderAttributedString = NSAttributedString(string: prompt, attributes: [
            .font: Face.text(), .foregroundColor: Tone.detail])
        search.describe(prompt)
    }

    func reset(_ title: String = "Library", prompt: String? = nil) {
        clearRows()
        header.stringValue = prompt ?? title
        done.title = prompt == nil ? "Done" : "Cancel"
        sections.isHidden = prompt != nil || title != "Library"
        for bar in [tools, optionBar, footer] {
            bar.arrangedSubviews.forEach { $0.removeFromSuperview() }
            bar.isHidden = true
        }
        tools.addArrangedSubview(searchPlate)
        searchPlate.isHidden = true
        name.stringValue = ""
        note("")
    }

    func clearRows() {
        list.arrangedSubviews.forEach { $0.removeFromSuperview() }
        scroll.contentView.scroll(to: .zero)
    }

    func note(_ message: String) {
        status.stringValue = message
        status.isHidden = message.isEmpty
    }

    func disableConfirmation() {
        (footer.arrangedSubviews.last as? NSButton)?.isEnabled = false
    }

    func confirmation(_ button: NSButton) {
        footer.isHidden = false
        footer.addArrangedSubview(NSView())
        (button as? PlateButton)?.look = .filled
        footer.addArrangedSubview(button)
    }
}

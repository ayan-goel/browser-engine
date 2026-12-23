import AppKit

private final class LibraryButton: NSButton {
    var chosen: () -> Void = {}
    @objc func choose() { chosen() }
}

private final class LibraryList: NSStackView {
    override var isFlipped: Bool { true }
}

final class LibraryView: NSView {
    let sections = NSSegmentedControl(labels: ["Bookmarks", "History", "Saved Tabs"],
                                      trackingMode: .selectOne, target: nil, action: nil)
    let search = NSSearchField()
    let name = NSTextField(string: "")
    let status = NSTextField(wrappingLabelWithString: "")
    let optionBar = NSStackView()
    private let tools = NSStackView()
    private let list = LibraryList()
    private let scroll = NSScrollView()
    private let footer = NSStackView()
    private let done = NSButton(title: "Done", target: nil, action: nil)
    private let header = NSTextField(labelWithString: "Library")

    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }

    func connect(_ sheet: LibrarySheet) {
        header.font = .systemFont(ofSize: 19, weight: .semibold)
        header.setContentHuggingPriority(.defaultLow, for: .horizontal)
        done.target = sheet
        done.action = #selector(sheet.cancel)
        done.keyEquivalent = "\u{1b}"
        sections.selectedSegment = 0
        sections.segmentDistribution = .fillEqually
        sections.target = sheet
        sections.action = #selector(sheet.switchSection)
        sections.describe("Library sections")
        search.maximumRecents = 0
        search.recentsAutosaveName = nil
        search.delegate = sheet
        search.target = sheet
        search.action = #selector(sheet.search)
        name.delegate = sheet
        name.usesSingleLineMode = true
        name.placeholderString = "Bookmark name"
        name.describe("Bookmark name")
        for field in [search as NSTextField, name] {
            field.setContentHuggingPriority(.defaultLow, for: .horizontal)
            field.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        }
        status.font = .systemFont(ofSize: 13)
        status.textColor = .secondaryLabelColor
        list.orientation = .vertical
        list.alignment = .leading
        list.spacing = 8
        list.edgeInsets = NSEdgeInsets(top: 4, left: 0, bottom: 8, right: 12)
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.documentView = list
        list.translatesAutoresizingMaskIntoConstraints = false
        let title = NSStackView(views: [header, NSView(), done])
        let stack = NSStackView(views: [title, sections, tools, optionBar, scroll, status, footer])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 12
        for view in stack.arrangedSubviews {
            view.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
        }
        addSubview(stack)
        stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -20),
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

    func reset(prompt: String? = nil) {
        clearRows()
        header.stringValue = prompt ?? "Library"
        done.title = prompt == nil ? "Done" : "Cancel"
        sections.isHidden = prompt != nil
        for bar in [tools, optionBar, footer] {
            bar.arrangedSubviews.forEach { $0.removeFromSuperview() }
            bar.isHidden = true
        }
        tools.addArrangedSubview(search)
        search.isHidden = true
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
        footer.addArrangedSubview(button)
    }

    func action(_ title: String, _ handler: @escaping () -> Void) {
        tools.isHidden = false
        if search.isHidden {
            optionBar.addArrangedSubview(button(title, handler))
            tools.isHidden = true
        } else {
            tools.addArrangedSubview(button(title, handler))
        }
    }

    func button(_ title: String, _ handler: @escaping () -> Void) -> NSButton {
        let item = LibraryButton(title: title, target: nil, action: nil)
        item.target = item
        item.action = #selector(item.choose)
        item.chosen = handler
        return item
    }

    func option(_ title: String, _ enabled: Bool, _ handler: @escaping (Bool) -> Void) {
        let check = button(title) { handler(!enabled) }
        check.setButtonType(.switch)
        check.state = enabled ? .on : .off
        check.setContentHuggingPriority(.defaultLow, for: .horizontal)
        optionBar.isHidden = false
        optionBar.addArrangedSubview(check)
        optionBar.addArrangedSubview(NSView())
    }

    func row(_ views: [NSView]) {
        let line = NSStackView()
        if views.count > 1 {
            let actions = NSStackView(views: Array(views.dropFirst()))
            for button in actions.arrangedSubviews.compactMap({ $0 as? NSButton }) {
                button.controlSize = .small
                button.font = .systemFont(ofSize: NSFont.smallSystemFontSize)
            }
            // Keep the full key readable alongside the controls at 440 pt.
            if bounds.width < 500 && views.count > 3 {
                line.orientation = .vertical
                line.alignment = .leading
            }
            line.addArrangedSubview(views[0])
            if line.orientation == .horizontal { line.addArrangedSubview(NSView()) }
            line.addArrangedSubview(actions)
        } else if let only = views.first {
            line.addArrangedSubview(only)
        }
        line.spacing = 8
        list.addArrangedSubview(line)
        let divider = NSBox()
        divider.boxType = .separator
        list.addArrangedSubview(divider)
        for view in [line, divider] {
            view.widthAnchor.constraint(equalTo: list.widthAnchor, constant: -12).isActive = true
        }
    }

    func address(_ address: String, label: String = "") -> NSView {
        let key = NSTextField(labelWithString: address)
        key.font = .monospacedSystemFont(ofSize: 11, weight: .regular)
        let info = NSStackView()
        info.orientation = .vertical
        info.alignment = .leading
        info.setHuggingPriority(.defaultLow, for: .horizontal)
        info.spacing = 2
        if !label.isEmpty {
            let title = NSTextField(labelWithString: label)
            title.font = .systemFont(ofSize: 13, weight: .semibold)
            title.lineBreakMode = .byTruncatingTail
            title.toolTip = label
            title.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            info.addArrangedSubview(title)
            title.widthAnchor.constraint(lessThanOrEqualToConstant: key.intrinsicContentSize.width).isActive = true
        }
        info.addArrangedSubview(key)
        info.setContentHuggingPriority(.defaultLow, for: .horizontal)
        return info
    }
}

import AppKit

final class BrowserChrome: NSView {
    let strip = NSScrollView()
    private let tabButtons = NSStackView()
    private var titles = [String]()
    private var active = -1
    let add = command("plus", "New tab")
    let back = command("chevron.left", "Back")
    let forward = command("chevron.right", "Forward")
    let refresh = command("arrow.clockwise", "Reload")
    let address = NSTextField()
    let find = PageFind(frame: .zero)
    let start = NSView()
    private let stage = NSView()
    private let message = NSTextField(labelWithString: "")
    private lazy var messageHeight = message.heightAnchor.constraint(equalToConstant: 0)
    var onSelect: ((Int) -> Void)?
    var onClose: ((Int) -> Void)?

    init(isPrivate: Bool) {
        super.init(frame: .zero)
        strip.drawsBackground = false
        strip.documentView = tabButtons
        tabButtons.translatesAutoresizingMaskIntoConstraints = false
        tabButtons.spacing = 4
        let row = bar([strip, add])
        let badge = NSTextField(labelWithString: isPrivate ? "Private · WebKit" : "WebKit")
        badge.textColor = isPrivate ? .systemPurple : .secondaryLabelColor
        badge.font = .systemFont(ofSize: 12, weight: .medium)
        badge.setContentHuggingPriority(.required, for: .horizontal)
        address.placeholderString = "Enter an address"
        address.setAccessibilityLabel("Address or search")
        address.bezelStyle = .roundedBezel
        address.lineBreakMode = .byTruncatingTail
        address.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        address.setContentHuggingPriority(.defaultLow, for: .horizontal)
        let toolbar = bar([back, forward, refresh, address, badge])
        message.alignment = .center
        message.lineBreakMode = .byTruncatingMiddle
        message.isHidden = true

        // Page layers must not paint over browser controls or a trusted origin.
        stage.clipsToBounds = true
        var edge = topAnchor
        for view in [row, toolbar, find, message, stage] {
            addSubview(view)
            view.translatesAutoresizingMaskIntoConstraints = false
            view.topAnchor.constraint(equalTo: edge).isActive = true
            view.leadingAnchor.constraint(equalTo: leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: trailingAnchor).isActive = true
            edge = view.bottomAnchor
        }
        NSLayoutConstraint.activate([
            tabButtons.leadingAnchor.constraint(equalTo: strip.contentView.leadingAnchor),
            tabButtons.topAnchor.constraint(equalTo: strip.contentView.topAnchor),
            tabButtons.heightAnchor.constraint(equalToConstant: 32),
            strip.heightAnchor.constraint(equalToConstant: 32),
            row.heightAnchor.constraint(equalToConstant: 38),
            toolbar.heightAnchor.constraint(equalToConstant: 44),
            stage.bottomAnchor.constraint(equalTo: bottomAnchor),
            messageHeight,
        ])
        configureStart(isPrivate)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }

    private static func command(_ name: String, _ label: String) -> NSButton {
        let button = NSButton(title: label, target: nil, action: nil)
        button.bezelStyle = .accessoryBarAction
        button.image = NSImage(systemSymbolName: name, accessibilityDescription: label)
        button.imagePosition = .imageOnly
        button.toolTip = label
        button.setAccessibilityLabel(label)
        button.widthAnchor.constraint(equalToConstant: 34).isActive = true
        return button
    }

    private func bar(_ views: [NSView]) -> NSStackView {
        let bar = NSStackView(views: views)
        bar.distribution = .fill
        bar.spacing = 6
        bar.edgeInsets = NSEdgeInsets(top: 0, left: 12, bottom: 0, right: 12)
        return bar
    }

    private func configureStart(_ isPrivate: Bool) {
        let title = NSTextField(labelWithString: isPrivate ? "Private window" : "New tab")
        title.font = .systemFont(ofSize: 32, weight: .semibold)
        let hint = NSTextField(labelWithString: "Press ⌘L to enter an address")
        hint.textColor = .secondaryLabelColor
        let stack = NSStackView(views: [title, hint])
        stack.orientation = .vertical
        if isPrivate {
            let notice = NSTextField(labelWithString: "Files you download stay on this Mac.")
            notice.textColor = .secondaryLabelColor
            stack.addArrangedSubview(notice)
        }
        start.addSubview(stack)
        stack.centerXAnchor.constraint(equalTo: start.centerXAnchor).isActive = true
        stack.centerYAnchor.constraint(equalTo: start.centerYAnchor).isActive = true
    }

    func show(_ content: NSView) {
        guard content.superview !== stage else { return }
        stage.subviews.forEach { $0.removeFromSuperview() }
        content.frame = stage.bounds
        content.autoresizingMask = [.width, .height]
        stage.addSubview(content)
    }

    func notice(error: String?, pending: URL?) {
        let text = error ?? pending.map { "Opening \($0.host ?? $0.scheme ?? "page")…" }
        guard message.stringValue != (text ?? "") else { return }
        message.stringValue = text ?? ""
        message.textColor = error == nil ? .secondaryLabelColor : .systemRed
        message.toolTip = text
        message.isHidden = text == nil
        messageHeight.constant = text == nil ? 0 : 26
    }

    func updateStrip(_ names: [String], selected: Int) {
        guard names != titles || selected != active else { return }
        titles = names
        active = selected
        tabButtons.arrangedSubviews.forEach { $0.removeFromSuperview() }
        for (index, name) in names.enumerated() {
            let tab = NSButton(title: name, target: self, action: #selector(selectTab(_:)))
            tab.setButtonType(.toggle)
            tab.bezelStyle = .accessoryBarAction
            tab.state = index == selected ? .on : .off
            tab.tag = index
            tab.toolTip = name
            tab.setAccessibilityLabel(name)
            tab.cell?.lineBreakMode = .byTruncatingTail
            tab.widthAnchor.constraint(equalToConstant: 160).isActive = true
            let close = Self.command("xmark", "Close " + name)
            close.tag = index
            close.target = self
            close.action = #selector(closeTab(_:))
            let group = NSStackView(views: [tab, close])
            group.spacing = 0
            tabButtons.addArrangedSubview(group)
        }
        layoutSubtreeIfNeeded()
        if tabButtons.arrangedSubviews.indices.contains(selected) {
            let button = tabButtons.arrangedSubviews[selected]
            tabButtons.scrollToVisible(button.frame)
        }
    }

    @objc private func closeTab(_ sender: NSButton) { onClose?(sender.tag) }

    @objc private func selectTab(_ sender: NSButton) {
        sender.state = .on
        onSelect?(sender.tag)
    }
}

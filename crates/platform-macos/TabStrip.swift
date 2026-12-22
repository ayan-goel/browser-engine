import AppKit

@MainActor
final class ReaderTab {
    var draft: String?
    private(set) var visitedFragment = false
    let page: ReaderPage
    let button: NSButton

    init(page: ReaderPage, owner: ReaderWindow) {
        self.page = page
        page.clipsToBounds = true
        page.setAccessibilityLabel("Document")
        button = NSButton(title: "Offline Reader", target: owner, action: #selector(owner.selectButton(_:)))
        button.setButtonType(.pushOnPushOff)
        button.lineBreakMode = .byTruncatingTail
        button.widthAnchor.constraint(equalToConstant: 168).isActive = true
        let initial = try? page.snapshot()
        if let initial { updateTitle(initial.title) }
        var committed = initial?.url
        page.onPresent = { [weak self, weak owner] frame in
            guard let self, let owner else { return }
            // Generation also advances on scroll and resize. Only a successful
            // address transition counts, including Back and Forward.
            if frame.error == nil, committed != frame.url {
                if committed != nil { owner.library?.visit(frame.url) }
                committed = frame.url
            }
            // Back can hide a fragment in forward history. Conservatively keep the
            // reader ineligible even after branching away from that history.
            if frame.url.contains("#") { visitedFragment = true }
            updateTitle(frame.title)
            if owner.page === self.page { owner.present(frame) }
        }
        page.onFailure = { [weak self, weak owner] error in
            guard let self, let owner, owner.page === self.page else { return }
            owner.showIssue(error.localizedDescription)
        }
    }

    private func updateTitle(_ title: String) {
        let name = title.isEmpty ? "Offline Reader" : title
        if button.title != name { button.title = name }
        button.setAccessibilityLabel("Tab, " + name)
    }
}

final class TabStrip: NSStackView {
    private let scroll = NSScrollView()
    private let buttons = NSStackView()

    init(owner: ReaderWindow) {
        super.init(frame: .zero)
        scroll.drawsBackground = false
        scroll.documentView = buttons
        buttons.spacing = 4
        addArrangedSubview(scroll)
        if owner.library != nil {
            addArrangedSubview(owner.button("books.vertical", "Library", #selector(owner.showLibrary)))
        }
        addArrangedSubview(owner.button("plus", "New Tab", #selector(owner.newTab)))
        addArrangedSubview(owner.button("xmark", "Close Tab", #selector(owner.closeTab)))
        edgeInsets = NSEdgeInsets(top: 0, left: 12, bottom: 0, right: 12)
        scroll.heightAnchor.constraint(equalToConstant: 30).isActive = true
        setAccessibilityLabel("Tabs")
    }

    required init?(coder: NSCoder) { nil }

    func add(_ button: NSButton) { buttons.addArrangedSubview(button) }
    func remove(_ button: NSButton) { button.removeFromSuperview() }

    func reveal(_ button: NSButton) {
        buttons.setFrameSize(buttons.fittingSize)
        buttons.layoutSubtreeIfNeeded()
        buttons.scrollToVisible(button.frame)
    }
}

extension ReaderWindow {
    func button(_ symbol: String, _ title: String, _ action: Selector) -> NSButton {
        let image = NSImage(systemSymbolName: symbol, accessibilityDescription: title)
        let button = NSButton(title: title, target: self, action: action)
        if let image {
            button.image = image
            button.imagePosition = .imageOnly
        }
        // Keep extra width in the address field on large windows.
        button.widthAnchor.constraint(equalToConstant: 36).isActive = true
        button.setAccessibilityLabel(title)
        button.bezelStyle = .accessoryBarAction
        button.toolTip = title
        return button
    }
}

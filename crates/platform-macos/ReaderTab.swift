import AppKit

@MainActor
final class ReaderTab {
    var draft: String?
    private(set) var visitedFragment = false
    let page: ReaderPage
    let button: TabRow

    init(page: ReaderPage, owner: ReaderWindow) {
        self.page = page
        page.clipsToBounds = true
        page.setAccessibilityLabel("Document")
        button = TabRow("Offline Reader", owner, #selector(owner.selectButton(_:)))
        let initial = try? page.snapshot()
        if let initial { describe(initial) }
        var committed = initial?.url
        page.onPresent = { [weak self, weak owner] frame in
            guard let self, let owner else { return }
            // Generation also advances on scroll and resize. Only a successful
            // address transition counts, including Back and Forward.
            let moved = frame.error == nil && committed != frame.url
            if moved {
                if committed != nil { owner.library?.visit(frame.url) }
                committed = frame.url
            }
            // Back can hide a fragment in forward history. Conservatively keep the
            // reader ineligible even after branching away from that history.
            if frame.url.contains("#") { visitedFragment = true }
            // A scroll presents a frame too and must not lay out the rail again.
            if describe(frame) { owner.rail.update() }
            if owner.page === self.page { owner.present(frame) }
        }
        page.onFailure = { [weak self, weak owner] error in
            guard let self, let owner, owner.page === self.page else { return }
            owner.showIssue(error.localizedDescription)
        }
    }

    /// Only a committed frame names a tab. A draft or a pending address never does.
    @discardableResult
    private func describe(_ frame: ReaderSnapshot) -> Bool {
        let name = frame.title.isEmpty ? "Offline Reader" : frame.title
        let changed = button.title != name || button.address != frame.url || button.waiting != (frame.pending != nil)
        guard changed else { return false }
        button.title = name
        button.address = frame.url
        button.waiting = frame.pending != nil
        button.describe("Tab, " + name)
        return true
    }
}

/// One tab in the rail. The selected row is a sheet of paper on the pine.
final class TabRow: RowButton {
    var address = "" { didSet { needsDisplay = true } }
    var waiting = false { didSet { needsDisplay = true } }
    /// Tells tabs with the same title apart. It repeats the committed address.
    var detail: String? {
        didSet {
            needsDisplay = true
            setAccessibilityHelp(detail)
            cell?.setAccessibilityHelp(detail)
        }
    }

    override init(_ title: String, _ target: AnyObject?, _ action: Selector?) {
        super.init(title, target, action)
        setButtonType(.pushOnPushOff)
        cell?.setAccessibilityRole(.radioButton)
        cell?.setAccessibilitySubrole(.tabButtonSubrole)
    }

    required init?(coder: NSCoder) { nil }

    var pageKey: String {
        address.split(separator: "/", omittingEmptySubsequences: true).last.map(String.init) ?? address
    }

    override func draw(_ dirtyRect: NSRect) {
        let chosen = state == .on
        if chosen { paintPlate(Tone.paper) } else if hovered || isHighlighted { paintPlate(Tone.railHover) }
        let mark = NSPoint(x: 8, y: (bounds.height - PageMark.size.height) / 2)
        PageMark.draw(Chapter(address), at: mark)
        if waiting {
            // A still mark reads the same with Reduce Motion on.
            Symbol.draw("ellipsis", in: NSRect(x: mark.x, y: mark.y + 14, width: 23, height: 16), Tone.rail, size: 11)
        }
        // The selected row leaves space for its close control.
        let end = bounds.width - (chosen ? 30 : 8)
        let line = NSRect(x: 39, y: detail == nil ? 0 : 5, width: end - 39, height: detail == nil ? bounds.height : 19)
        title.draw(in: line, Face.text(13, chosen ? .semibold : .regular), chosen ? Tone.rail : Tone.railText)
        detail?.draw(in: NSRect(x: 39, y: 23, width: end - 39, height: 15), Face.mono(10),
                     chosen ? Tone.fixed(0x3c5b54) : Tone.railDetail)
    }
}

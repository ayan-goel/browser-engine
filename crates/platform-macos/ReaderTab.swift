import AppKit

@MainActor
final class ReaderTab {
    var draft: String?
    private(set) var visitedFragment = false
    /// The new tab page covers this tab's home document until it is left.
    var showsStart: Bool { didSet { retitle() } }
    let page: ReaderPage
    let button: TabRow

    init(page: ReaderPage, owner: ReaderWindow, start: Bool = false) {
        self.page = page
        showsStart = start
        page.clipsToBounds = true
        page.setAccessibilityLabel("Document")
        button = TabRow("Offline Reader", owner, #selector(owner.selectButton(_:)))
        let initial = try? page.snapshot()
        if let initial { describe(initial) }
        retitle()
        var committed = initial?.url
        page.onPresent = { [weak self, weak owner] frame in
            guard let self, let owner else { return }
            let opened = committed != nil
            // Generation also advances on scroll and resize. Only a successful
            // address transition counts, including Back and Forward.
            let moved = frame.error == nil && committed != frame.url
            if moved {
                if opened { owner.library?.visit(frame.url) }
                committed = frame.url
            }
            // Back can hide a fragment in forward history. Conservatively keep the
            // reader ineligible even after branching away from that history.
            if frame.url.contains("#") { visitedFragment = true }
            // Only a later commit leaves the start page. The first frame is the
            // home document beneath it, and a failure keeps it in place.
            let left = showsStart && opened && frame.error == nil && (moved || frame.replacedDocument)
            if left { showsStart = false }
            // A scroll presents a frame too and must not lay out the rail again.
            if describe(frame) || left { owner.updateTabs() }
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
        title = frame.title.isEmpty ? "Offline Reader" : frame.title
        let changed = button.title != name || button.address != frame.url || button.waiting != (frame.pending != nil)
        guard changed else { return false }
        button.address = frame.url
        button.waiting = frame.pending != nil
        retitle()
        return true
    }

    private var title = "Offline Reader"
    var name: String { showsStart ? "New Tab" : title }

    private func retitle() {
        button.start = showsStart
        button.title = name
        button.describe("Tab, " + name)
    }
}

/// One tab in the rail. The selected row is a sheet of paper on the pine.
final class TabRow: RowButton {
    var address = "" { didSet { needsDisplay = true } }
    var start = false { didSet { needsDisplay = true } }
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
        if start { Compass.draw(at: NSPoint(x: mark.x + 2, y: mark.y + 4), chosen ? Tone.rail : Tone.railText) }
        else { PageMark.draw(Chapter(address), at: mark) }
        if waiting {
            // A still mark reads the same with Reduce Motion on.
            Symbol.draw("ellipsis", in: NSRect(x: mark.x, y: mark.y + 14, width: 23, height: 16), start ? Tone.railDetail : Tone.rail, size: 11)
        }
        // The selected row leaves space for its close control.
        let end = bounds.width - (chosen ? 30 : 8)
        let line = NSRect(x: 39, y: detail == nil ? 0 : 5, width: end - 39, height: detail == nil ? bounds.height : 19)
        title.draw(in: line, Face.text(13, chosen ? .semibold : .regular), chosen ? Tone.rail : Tone.railText)
        detail?.draw(in: NSRect(x: 39, y: 23, width: end - 39, height: 15), Face.mono(10),
                     chosen ? Tone.fixed(0x3c5b54) : Tone.railDetail)
    }
}

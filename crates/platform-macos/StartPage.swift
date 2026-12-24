import AppKit

/// One line of the contents page.
final class ChapterRow: RowButton {
    let chapter: Chapter
    override var rounding: CGFloat { 4 }

    init(_ chapter: Chapter, _ target: StartPage) {
        self.chapter = chapter
        super.init(chapter.title, target, #selector(StartPage.choose(_:)))
        describe(chapter.title)
        cell?.setAccessibilityHelp(chapter.key)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        if isEnabled && (hovered || isHighlighted) {
            Tone.hover.setFill()
            NSRect(x: 0, y: 1, width: bounds.width, height: bounds.height - 1).fill()
        }
        Tone.line.setFill()
        NSRect(x: 0, y: 0, width: bounds.width, height: 1).fill()
        let line = NSRect(x: 0, y: 1, width: bounds.width, height: bounds.height - 1)
        let ink = isEnabled ? Tone.text : Tone.detail
        chapter.number.draw(in: line, Face.mono(), Tone.detail)
        let wide = bounds.width >= 430
        title.draw(in: NSRect(x: 40, y: 1, width: line.width - (wide ? 170 : 70), height: line.height),
                   Face.title(bounds.width < 460 ? 17 : 21), ink)
        if wide {
            chapter.key.draw(in: NSRect(x: line.width - 126, y: 1, width: 86, height: line.height), Face.mono(), Tone.detail)
        }
        Symbol.draw("arrow.up.right", in: NSRect(x: line.width - 26, y: 1, width: 24, height: line.height), ink, size: 13)
    }
}

/// The new tab page. It covers its own tab's page until that tab commits a
/// chapter, so closing or switching never loses a separate loading reader.
final class StartPage: Plate {
    private weak var owner: ReaderWindow?
    private(set) var rows: [ChapterRow] = []
    private let picture = Stillwater()
    private let eyebrow = NSTextField(labelWithString: "OFFLINE COLLECTION")
    private let heading = NSTextField(labelWithString: "Field Notes")
    private let count = NSTextField(labelWithString: "\(Chapter.allCases.count) pages")
    private let footer = NSTextField(labelWithString: "These pages are stored on this Mac.")
    private let rule = Plate(Tone.line)

    init(owner: ReaderWindow) {
        self.owner = owner
        super.init(frame: .zero)
        fill = Tone.canvas
        rows = Chapter.allCases.map { ChapterRow($0, self) }
        heading.textColor = Tone.text
        eyebrow.font = Face.mono(11, .semibold)
        eyebrow.textColor = Tone.rust
        for label in [count, footer] {
            label.font = Face.text()
            label.textColor = Tone.detail
        }
        count.alignment = .right
        for view in [picture, eyebrow, heading, count] + rows + [rule, footer] as [NSView] { addSubview(view) }
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("New Tab")
    }

    required init?(coder: NSCoder) { nil }
    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        switch event.keyCode {
        case 53: owner?.stopPage()
        case 125: window?.makeFirstResponder(rows.first)
        case 126: window?.makeFirstResponder(rows.last)
        default: super.keyDown(with: event)
        }
    }

    override func cancelOperation(_ sender: Any?) { owner?.stopPage() }

    /// Rows rest while their own tab loads. Stop or a failure returns them.
    func show(loading: Bool) {
        for row in rows where row.isEnabled == loading { row.isEnabled = !loading }
    }

    @objc func choose(_ row: ChapterRow) {
        // A retained row can fire after its tab left the start page.
        guard window != nil, rows.contains(where: { $0 === row }), let owner,
              owner.tabCount > 0, owner.currentTab.showsStart else { return }
        owner.window.makeFirstResponder(self)
        owner.openFromStart(row.chapter.url)
    }

    override func layout() {
        super.layout()
        let width = min(bounds.width - (bounds.width < 600 ? 60 : 152), 760)
        let left = floor((bounds.width - width) / 2)
        let height = bounds.height
        // Three full targets come first. A short window drops the picture,
        // then the eyebrow and footer, and never a chapter.
        let small = height < 340
        let art = height > 425 ? min(bounds.width * Stillwater.sheet.height / Stillwater.sheet.width, height - 365) : 0
        picture.isHidden = art == 0
        picture.frame = NSRect(x: 0, y: 0, width: bounds.width, height: art)
        var y = art + (small ? 4 : min(38, (height - art) / 10))
        eyebrow.isHidden = small
        eyebrow.frame = NSRect(x: left - 2, y: y, width: width, height: 17)
        y += small ? 0 : 23
        let line: CGFloat = small ? 38 : (bounds.width < 600 ? 50 : 62)
        heading.font = Face.title(small ? 26 : (bounds.width < 600 ? 36 : 48))
        heading.frame = NSRect(x: left - 3, y: y, width: width - 70, height: line)
        count.frame = NSRect(x: left + width - 70, y: y + line - (small ? 26 : 29), width: 72, height: 18)
        y += line + (small ? 4 : 18)
        let step = min(66, floor((height - y - (small ? 4 : 62)) / 3))
        for row in rows {
            row.frame = NSRect(x: left, y: y, width: width, height: step)
            y += step
        }
        rule.frame = NSRect(x: left, y: y, width: width, height: 1)
        footer.isHidden = small
        footer.frame = NSRect(x: left - 2, y: y + 20, width: width, height: 20)
    }
}

extension ReaderWindow {
    /// Keep the overlay in step with the selected tab. Its page stays hidden
    /// so neither keys nor an assistive client can reach a covered link.
    func showStart(_ frame: ReaderSnapshot?) {
        let visible = currentTab.showsStart
        if visible, start.superview == nil {
            start.frame = page.superview?.bounds ?? .zero
            start.autoresizingMask = [.width, .height]
            page.superview?.addSubview(start)
        } else if !visible, start.superview != nil {
            let focused = window.firstResponder as? NSView
            // Leave a draft alone. Otherwise reading starts at the new page.
            let hand = focused?.isDescendant(of: start) == true
                || (location.currentEditor() != nil && currentTab.draft == nil)
            start.removeFromSuperview()
            page.isHidden = false
            if hand { window.makeFirstResponder(page) }
        }
        page.isHidden = visible
        start.show(loading: visible && frame?.pending != nil)
    }

    func openFromStart(_ address: String) {
        page.open(address)
        // The home document is already committed under this page, so opening
        // it again is a move within one document and delivers no replacement.
        if let frame = try? page.snapshot(), frame.pending == nil, frame.error == nil { leaveStart() }
    }

    func leaveStart() {
        guard currentTab.showsStart, let frame = try? page.snapshot() else { return }
        currentTab.showsStart = false
        updateTabs()
        present(frame)
    }
}

import AppKit

enum Chapter: Int, CaseIterable {
    case index, guide, color

    var title: String {
        switch self {
        case .index: return "Reading the web"
        case .guide: return "Where the line breaks"
        case .color: return "The color of a pixel"
        }
    }

    var key: String {
        switch self {
        case .index: return "index.html"
        case .guide: return "guide.html"
        case .color: return "color.html"
        }
    }

    var url: String { "fixture://reader/" + key }
}

@MainActor
final class ChapterRow: NSButton {
    let chapter: Chapter
    var ink = Ink(dark: false)

    init(_ chapter: Chapter) {
        self.chapter = chapter
        super.init(frame: .zero)
        title = chapter.title
        isBordered = false
        setAccessibilityLabel(chapter.title)
        cell?.setAccessibilityLabel(chapter.title)
        setAccessibilityHelp(chapter.key)
        focusRingType = .exterior
    }

    required init?(coder: NSCoder) { nil }
    override var isFlipped: Bool { true }

    override func draw(_ dirtyRect: NSRect) {
        if isHighlighted {
            ink.field.setFill()
            bounds.fill()
        }
        ink.line.setFill()
        NSRect(x: 0, y: 0, width: bounds.width, height: 1).fill()
        let mono = NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
        let font = NSFont(name: "Georgia", size: bounds.width < 460 ? 17 : 21) ?? .systemFont(ofSize: 18)
        func draw(_ value: String, at x: CGFloat, _ face: NSFont, _ color: NSColor) {
            let attributes: [NSAttributedString.Key: Any] = [.font: face, .foregroundColor: color]
            let height = (value as NSString).size(withAttributes: attributes).height
            (value as NSString).draw(at: .init(x: x, y: floor((bounds.height - height) / 2)),
                                     withAttributes: attributes)
        }
        draw("0" + String(chapter.rawValue + 1), at: 0, mono, ink.detail)
        draw(title, at: 40, font, ink.text)
        if bounds.width >= 430 { draw(chapter.key, at: bounds.width - 116, mono, ink.detail) }
        draw("↗", at: bounds.width - 19, .systemFont(ofSize: 17), ink.text)
    }
}

@MainActor
final class ChapterPicker: Plate {
    let rows = Chapter.allCases.map { ChapterRow($0) }
    private let picture = NSImageView()
    private let heading = NSTextField(labelWithString: "Field Notes")
    private let count = NSTextField(labelWithString: "3 pages")
    private let eyebrow = NSTextField(labelWithString: "OFFLINE COLLECTION")
    private let footer = NSTextField(labelWithString: "These pages are stored on this Mac.")
    private let rule = Plate()
    private let ink: Ink

    init(ink: Ink, owner: StudyWindow) {
        self.ink = ink
        super.init(frame: .zero)
        fill = ink.dark ? .ink(0x182b29) : .ink(0xf8f6ef)
        // A fixed trusted illustration belongs to this study's chrome.
        // No document URL or caller-specified path reaches AppKit.
        let art = URL(fileURLWithPath: "tests/chrome-study/Stillwater.svg")
        picture.image = NSImage(contentsOf: art)
        precondition(picture.image?.isValid == true, "Missing Stillwater illustration")
        picture.imageScaling = .scaleProportionallyUpOrDown
        picture.setAccessibilityElement(false)
        heading.textColor = ink.text
        eyebrow.font = .monospacedSystemFont(ofSize: 11, weight: .semibold)
        eyebrow.textColor = ink.dark ? .ink(0xf1b57e) : .ink(0x835031)
        for label in [count, footer] {
            label.font = .systemFont(ofSize: 13)
            label.textColor = ink.detail
        }
        rule.fill = ink.line
        for view in [picture, heading, count, eyebrow, footer, rule] as [NSView] { addSubview(view) }
        for row in rows {
            row.ink = ink
            row.target = owner
            row.action = #selector(StudyWindow.chooseChapter(_:))
            addSubview(row)
        }
        for (a, b) in zip(rows, rows.dropFirst()) { a.nextKeyView = b }
    }

    required init?(coder: NSCoder) { nil }

    override func layout() {
        super.layout()
        let w = bounds.width, h = bounds.height
        let inset: CGFloat = w < 600 ? 30 : 76
        let width = w - 2 * inset
        // Give the three actions priority over artwork and optional copy.
        // Keep a minimum 44 pt target even in the 440 × 300 window.
        let small = h < 340
        let art = h > 425 ? min(w * 267 / 820, h - 365) : 0
        picture.isHidden = art == 0
        picture.frame = NSRect(x: 0, y: 0, width: w, height: art)
        let y = art + (small ? 6 : min(40, (h - art) / 10))
        eyebrow.isHidden = small
        eyebrow.frame = .init(x: inset, y: y, width: width, height: 17)
        let header: CGFloat = small ? 38 : (w < 600 ? 52 : 64)
        let top = y + (small ? 0 : 23)
        heading.font = NSFont(name: "Georgia", size: small ? 26 : (w < 600 ? 36 : 48))
        heading.frame = .init(x: inset - 2, y: top, width: width - 68, height: header)
        count.frame = .init(x: w - inset - 58, y: top + header - (small ? 27 : 30), width: 58, height: 18)
        count.alignment = .right
        let first = top + header + (small ? 4 : 18)
        let step = min(66, floor((h - first - (small ? 4 : 62)) / 3))
        for (i, row) in rows.enumerated() {
            row.frame = .init(x: inset, y: first + CGFloat(i) * step, width: width, height: step)
        }
        let end = first + 3 * step
        rule.frame = .init(x: inset, y: end, width: width, height: 1)
        footer.isHidden = small
        footer.frame = .init(x: inset, y: end + 21, width: width, height: 22)
    }
}

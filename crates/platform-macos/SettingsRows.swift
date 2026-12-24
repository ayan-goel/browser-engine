import AppKit

/// Describes a command the way a switch describes its preference.
private final class PreferenceCell: NSView {
    private let title: String
    private let effect: String
    override var isFlipped: Bool { true }

    init(_ title: String, _ effect: String) {
        self.title = title
        self.effect = effect
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.staticText)
        setAccessibilityValue(title + ", " + effect)
    }

    required init?(coder: NSCoder) { nil }
    override var intrinsicContentSize: NSSize { NSSize(width: effect.width(Face.text(12)) + 38, height: 68) }

    override func draw(_ dirtyRect: NSRect) {
        Symbol.draw("arrow.counterclockwise", in: NSRect(x: 0, y: 0, width: 28, height: bounds.height), Tone.rust)
        title.draw(in: NSRect(x: 36, y: 14, width: bounds.width - 36, height: 20), Face.text(13, .semibold), Tone.text)
        effect.draw(in: NSRect(x: 36, y: 34, width: bounds.width - 36, height: 18), Face.text(12), Tone.detail)
    }
}

extension LibrarySheet {
    /// The two saved preferences and their reset. Turning either on is the
    /// person's explicit consent, exactly as in the Library's own sections.
    func showSettings(_ state: ProfileClient.State) {
        content.row([content.option("Record history", state.recording,
                                    effect: "Keep a list of pages opened in ordinary windows.",
                                    symbol: "clock.arrow.circlepath") { [weak self] on in
            self?.apply(.history(on))
        }])
        content.row([content.option("Allow saving tabs", state.restoring,
                                    effect: "Save a window when you choose. Nothing reopens by itself.",
                                    symbol: "rectangle.on.rectangle") { [weak self] on in
            if on { self?.apply(.restore(true)) } else { self?.prompt(.disable) }
        }])
        let reset = content.button("Reset Preferences…") { [weak self] in self?.prompt(.reset) }
        content.row([PreferenceCell("Start over", "Turn both off and remove saved tabs."), reset])
        (reset as? PlateButton)?.look = .outlined
        content.note("Private windows never use these. Light, dark and contrast follow the system.")
        panel.makeFirstResponder(nil)
    }
}

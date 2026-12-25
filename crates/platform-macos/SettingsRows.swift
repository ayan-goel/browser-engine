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
    override var intrinsicContentSize: NSSize { NSSize(width: effect.width(Face.text(11)) + 26, height: 68) }

    override func draw(_ dirtyRect: NSRect) {
        title.draw(in: NSRect(x: 24, y: 9, width: bounds.width - 24, height: 18), Face.text(), Tone.text)
        effect.draw(in: NSRect(x: 24, y: 29, width: bounds.width - 24, height: 16), Face.text(11), Tone.detail)
    }
}

extension LibrarySheet {
    /// The two saved preferences and their reset. Turning either on is the
    /// person's explicit consent, exactly as in the Library's own sections.
    func showSettings(_ state: ProfileClient.State) {
        content.row([content.option("Record history", state.recording,
                                    effect: "Keep a list of pages opened in ordinary windows, and how far you read each one.") { [weak self] on in
            self?.apply(.history(on))
        }])
        content.row([content.option("Allow saving tabs", state.restoring,
                                    effect: "Save a window when you choose. Nothing reopens by itself.") { [weak self] on in
            if on { self?.apply(.restore(true)) } else { self?.prompt(.disable) }
        }])
        let reset = content.button("Reset Preferences…") { [weak self] in self?.prompt(.reset) }
        content.row([PreferenceCell("Start over", "Turn both off and remove saved tabs."), reset])
        content.note("Private windows never use these.")
        panel.makeFirstResponder(nil)
    }
}
